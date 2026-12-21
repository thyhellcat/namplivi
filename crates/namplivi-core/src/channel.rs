//! The channel between the application and the plugin: a TCP connection on the loopback
//! address, which the plugin opens to the application. The application listens on a port of its
//! choosing and writes it, with a token the plugin must send back, in the discovery file.
//!
//! Every message is one frame: the magic [`FRAME_MAGIC`] (u32), the length of the payload (u32),
//! then the payload. The payload is the length of its JSON body (u32), the body, then an
//! attachment of raw bytes, empty for most messages: a state package travels there. Integers are
//! little-endian.
//!
//! The frame, the plugin's first message ([`Hello`]: `type`, `protocol`, `token`) and the
//! application's answer (`welcome` or `refused`, with its `protocol`) never change, whatever the
//! protocol version: an application and a plugin of different versions can always tell each
//! other so. Everything after the welcome belongs to the version [`PROTOCOL`] numbers.
//!
//! The welcome also says what the application holds for every instance ([`Held`]): whether the
//! emergency mute holds (`muted`), so that an instance linked during it starts cut, before any
//! request, and the machine's sound settings (`soundSettings`).
//!
//! After the welcome, the application asks and the plugin answers: each request carries an `id`,
//! which its `reply` repeats. The plugin also sends, unasked, its `telemetry`, and the chain its
//! host gave it, an undo for example (`state`).
//!
//! Either side may change the chain at any time. The plugin counts the chains its host gives it from
//! its first message on, 0 then; its `state` carries the count, and each edit of the application, a
//! `publish` or `parameters`, the one it was made under (`hostStates`). An edit made under another
//! count than the plugin's is cancelled: it would bring back the chain the host took away.
//!
//! A request a plugin does not know goes unanswered: the application sends the tuner's requests
//! only to an instance whose first message says `tuner`.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::loudness::Uncorrected;
use crate::project::{self, Project};
use crate::sound_settings::SoundSettings;
use crate::state_package::{self, InputMode, MAX_BODY_BYTES};
use crate::tabs::InstanceId;
use crate::text::{fill, t};
use crate::tuner::{Heard, Reading, TunerSettings};

/// The version of everything the channel carries after the welcome. Both sides refuse any other.
pub const PROTOCOL: u32 = 4;
/// "NPLC", read as a little-endian u32: the first bytes of every frame.
pub const FRAME_MAGIC: u32 = u32::from_le_bytes(*b"NPLC");
/// The largest payload: a state package and its message.
pub const MAX_PAYLOAD_BYTES: u64 = MAX_BODY_BYTES + 16 * 1024 * 1024;
/// The largest JSON body of a message.
pub const MAX_BODY_JSON_BYTES: usize = 16 * 1024 * 1024;

/// The message types, as the `type` field of the body says them.
pub mod kind {
    pub const HELLO: &str = "hello";
    pub const WELCOME: &str = "welcome";
    pub const REFUSED: &str = "refused";
    /// From a second copy of the application to the first: come to the front.
    pub const SHOW: &str = "show";
    /// From `namplivi.exe --quit` to the running copy: close as Quit does. The copy answers
    /// with one of the three below once its close has gone through or been refused.
    pub const QUIT: &str = "quit";
    pub const CLOSING: &str = "closing";
    pub const KEPT: &str = "kept";
    pub const DIALOG_OPEN: &str = "dialogOpen";
    /// From the plugin, already linked: its tab comes to the front.
    pub const EDIT: &str = "edit";
    pub const REPLY: &str = "reply";
    pub const TELEMETRY: &str = "telemetry";
    /// From the plugin: its host gave it another chain, whose package is the attachment, empty
    /// without a chain ([`super::HostState`]).
    pub const STATE: &str = "state";
    /// A new state package to play, in the attachment. `measured` may list what the application
    /// measured of its models (`plan::measurements_json`), and the reply's `uncorrected` the blocks
    /// Normalized cannot correct (`loudness::Uncorrected::listed`), which the first message and the
    /// reply to new values give too: each side does without the other's when it is missing.
    pub const PUBLISH: &str = "publish";
    /// New parameter values for the plan that plays, and the state package that holds them.
    pub const PARAMETERS: &str = "parameters";
    pub const PARAMETER_POLL: &str = "parameterPoll";
    pub const METER_START: &str = "meterStart";
    pub const METER_CANCEL: &str = "meterCancel";
    pub const METER_POLL: &str = "meterPoll";
    /// The emergency mute on (`muted` true) or lifted: the instance's output falls to zero at
    /// once, with no fade, or comes back.
    pub const MUTE: &str = "mute";
    /// The machine's sound settings, which take effect at once: `settings` is the whole object the
    /// engine takes ([`super::sound_settings`]). No reply is asked for.
    pub const SOUND_SETTINGS: &str = "soundSettings";
    /// The instance's tuner on (`on` true) or off, with every setting ([`super::tuner_request`]).
    pub const TUNER: &str = "tuner";
    /// What the instance's tuner heard last ([`super::tuner_reading`]).
    pub const TUNER_POLL: &str = "tunerPoll";
}

/// One message: its JSON body and its attachment.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub body: Value,
    pub attachment: Vec<u8>,
}

impl Message {
    pub fn new(body: Value) -> Message {
        Message {
            body,
            attachment: Vec::new(),
        }
    }

    /// The `type` of the body, empty when it has none.
    pub fn kind(&self) -> &str {
        self.body.get("type").and_then(Value::as_str).unwrap_or("")
    }
}

/// Writes `message` as one frame.
pub fn write(stream: &mut impl Write, message: &Message) -> io::Result<()> {
    let body = serde_json::to_vec(&message.body).expect("a JSON value always writes");
    let payload = 4 + body.len() as u64 + message.attachment.len() as u64;
    if body.len() > MAX_BODY_JSON_BYTES || payload > MAX_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "message too large",
        ));
    }
    let mut head = Vec::with_capacity(12 + body.len());
    head.extend_from_slice(&FRAME_MAGIC.to_le_bytes());
    head.extend_from_slice(&(payload as u32).to_le_bytes());
    head.extend_from_slice(&(body.len() as u32).to_le_bytes());
    head.extend_from_slice(&body);
    stream.write_all(&head)?;
    stream.write_all(&message.attachment)?;
    stream.flush()
}

/// Reads one frame. A frame that is not one of the channel's is an `InvalidData` error: the
/// connection is not worth keeping.
pub fn read(stream: &mut impl Read) -> io::Result<Message> {
    let invalid = |what: &str| io::Error::new(io::ErrorKind::InvalidData, what.to_string());
    let mut head = [0u8; 8];
    stream.read_exact(&mut head)?;
    if u32::from_le_bytes(head[..4].try_into().expect("4 bytes")) != FRAME_MAGIC {
        return Err(invalid("not a frame of the channel"));
    }
    let payload = u64::from(u32::from_le_bytes(head[4..].try_into().expect("4 bytes")));
    if !(4..=MAX_PAYLOAD_BYTES).contains(&payload) {
        return Err(invalid("frame length"));
    }
    let mut length = [0u8; 4];
    stream.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length) as u64;
    if length > payload - 4 || length as usize > MAX_BODY_JSON_BYTES {
        return Err(invalid("body length"));
    }
    let mut body = vec![0u8; length as usize];
    stream.read_exact(&mut body)?;
    let mut attachment = vec![0u8; (payload - 4 - length) as usize];
    stream.read_exact(&mut attachment)?;
    let body = serde_json::from_slice(&body).map_err(|_| invalid("body"))?;
    Ok(Message { body, attachment })
}

/// The plugin's first message: who it is, and the version it speaks. Its state package, if it
/// has one, is the attachment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hello {
    pub protocol: u32,
    pub token: String,
    pub instance: InstanceId,
    /// The host's name for the track, when the host gives one.
    pub track: Option<String>,
    /// The host's name, when it gives one.
    pub host: Option<String>,
    /// The `NAMPLIVI_FEATURE_*` bits of the plugin's engine.
    pub features: u32,
    /// The instance answers the tuner's requests. Its engine's tuner feature alone does not say
    /// so: the engine has it in plugins whose link has no such request.
    pub tuner: bool,
    /// The blocks of the instance's chain that Normalized cannot correct.
    pub uncorrected: Vec<Uncorrected>,
}

impl Hello {
    /// The message, without `uncorrected`, which only a plugin's engine writes.
    pub fn to_json(&self) -> Value {
        json!({
            "type": kind::HELLO,
            "protocol": self.protocol,
            "token": self.token,
            "instance": self.instance.0,
            "track": self.track,
            "host": self.host,
            "features": self.features,
            "tuner": self.tuner,
        })
    }

    fn parse(body: &Value) -> Option<Hello> {
        let text = |key: &str| body.get(key).and_then(Value::as_str).map(str::to_string);
        let number = |key: &str| {
            body.get(key)
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
        };
        let named = |key: &str| text(key).filter(|name| !name.trim().is_empty());
        Some(Hello {
            protocol: number("protocol")?,
            token: text("token")?,
            instance: InstanceId(text("instance").filter(|id| !id.is_empty())?),
            track: named("track"),
            host: named("host"),
            features: number("features").unwrap_or(0),
            tuner: body.get("tuner").and_then(Value::as_bool).unwrap_or(false),
            uncorrected: Uncorrected::listed(body.get("uncorrected")),
        })
    }
}

/// What the application makes of a first message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    /// The plugin is admitted: the application answers [`welcome`].
    Welcome(Hello),
    /// A plugin of another protocol version: the application answers [`refused`] and says why.
    Refused { theirs: u32 },
    /// A second copy of the application asks this one to come to the front.
    Show,
    /// `namplivi.exe --quit` asks this copy to close.
    Quit,
    /// Not a first message of the channel, or not with this application's token: the connection
    /// closes without an answer.
    Intruder,
}

/// What an instance holds: the chain of its package, and the files the package brings, by
/// fingerprint, for the chain's paths this machine lacks. Without a package, an empty chain.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldChain {
    /// The name the package gives the chain, which the plugin's window shows.
    pub name: String,
    /// How the instance takes a stereo input.
    pub input_mode: InputMode,
    /// The instance plays a chain listened to, not `project`'s, which is the tab's own: the host saved
    /// it while a picker tried one.
    pub listened: bool,
    pub project: Project,
    pub files: Vec<(String, Vec<u8>)>,
}

impl HeldChain {
    /// Reads the whole of `package`, empty when the instance has no chain.
    pub fn read(package: &[u8]) -> Result<HeldChain, OpeningError> {
        if package.is_empty() {
            return Ok(HeldChain::default());
        }
        let contents = state_package::read(package).map_err(|e| OpeningError(format!("{e:?}")))?;
        let document = serde_json::to_vec(&contents.project).expect("a JSON value always writes");
        let project = project::parse(&document, Path::new(""))
            .map_err(|e| OpeningError(format!("project: {e:?}")))?;
        Ok(HeldChain {
            name: contents.name,
            input_mode: contents.input_mode,
            listened: contents.listened,
            project,
            files: contents.files,
        })
    }
}

/// Another chain the host gave a linked instance, as its message [`kind::STATE`] says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostState {
    /// How many the host gave since the link, this one included.
    pub count: u64,
    /// The blocks of that chain Normalized cannot correct.
    pub uncorrected: Vec<Uncorrected>,
    pub chain: Result<HeldChain, OpeningError>,
}

impl HostState {
    /// `None` for a message that does not say its count.
    pub fn read(message: &Message) -> Option<HostState> {
        Some(HostState {
            count: message.body.get("hostStates").and_then(Value::as_u64)?,
            uncorrected: Uncorrected::listed(message.body.get("uncorrected")),
            chain: HeldChain::read(&message.attachment),
        })
    }
}

/// What the Journal says of a chain the host gave the instance of the tab named `tab`, which
/// shows it.
pub fn host_chain_text(tab: &str) -> String {
    fill(
        // TRANSLATORS: {0} is the name of the instance's tab.
        &t("{0}: the DAW changed this instance's chain; its tab now shows the new one."),
        &[tab],
    )
}

/// What the application says, and the Journal keeps, when it cannot read that chain.
pub fn host_chain_unreadable_text(tab: &str) -> String {
    fill(
        &t(
            // TRANSLATORS: {0} is the name of the instance's tab.
            "{0}: the DAW gave this instance a chain Namplivi cannot read; its tab still shows the previous one, and the next change in that tab will replace the DAW's chain.",
        ),
        &[tab],
    )
}

/// What the application says when a dialog's choice was for a block that went meanwhile: nothing
/// is changed.
pub fn block_gone_text() -> String {
    t("The DAW removed this block from the chain meanwhile: nothing was changed.")
}

/// Reads the first message of a connection, with `token` the one this application wrote. The
/// token is checked before the version: only a caller that read the discovery file learns of it.
pub fn admit(message: &Message, token: &str) -> Admission {
    let body = &message.body;
    if body.get("token").and_then(Value::as_str) != Some(token) {
        return Admission::Intruder;
    }
    if message.kind() == kind::SHOW {
        return Admission::Show;
    }
    if message.kind() == kind::QUIT {
        return Admission::Quit;
    }
    if message.kind() != kind::HELLO {
        return Admission::Intruder;
    }
    let Some(theirs) = body
        .get("protocol")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
    else {
        return Admission::Intruder;
    };
    if theirs != PROTOCOL {
        return Admission::Refused { theirs };
    }
    Hello::parse(body).map_or(Admission::Intruder, Admission::Welcome)
}

/// What the application holds for every instance, which its welcome says and a message repeats at each
/// change.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    /// The emergency mute holds.
    pub muted: bool,
    pub sound: SoundSettings,
}

/// The application's answer to an admitted plugin.
pub fn welcome(held: &Held) -> Message {
    Message::new(json!({
        "type": kind::WELCOME,
        "protocol": PROTOCOL,
        "muted": held.muted,
        "soundSettings": held.sound.to_json(),
    }))
}

/// The application's answer to a plugin of another version.
pub fn refused() -> Message {
    Message::new(json!({ "type": kind::REFUSED, "protocol": PROTOCOL }))
}

/// What the application says when it refuses a plugin of protocol `theirs`: what to do, with no
/// protocol number, which only the log gives. The plugin's window says the same two sentences.
pub fn refusal_text(theirs: u32) -> String {
    if theirs < PROTOCOL {
        older_plugin_text()
    } else {
        t("This Namplivi application is older than the plugin. Update Namplivi.")
    }
}

/// What to do about a plugin older than this application: music software left open during an
/// update keeps the plugin it loaded.
pub fn older_plugin_text() -> String {
    t(
        "Your music software uses an older version of the Namplivi plugin. Close it so that the plugin is updated, then open it again. If this message comes back, keep your music software closed and reinstall Namplivi.",
    )
}

/// What the application says when the instance refuses the chain it was sent: it keeps playing
/// the one it had. The reason, in the words of the plugin or of the channel, goes to the log: it
/// may be in another language than the application's.
pub fn instance_error_text() -> String {
    t("The instance keeps its previous chain.")
}

/// What the application says when an instance's chain cannot be read.
pub fn unreadable_text() -> String {
    t("The instance's chain could not be read: its tab does not open.")
}

/// A remote tab ready to open: the instance, the tab's name, the instance's chain, and the
/// files its package holds, by fingerprint, for the chain's paths this machine lacks.
#[derive(Clone, Debug)]
pub struct Opening {
    pub instance: InstanceId,
    pub name: String,
    /// The name the instance's package gives its chain, which the plugin's window shows; empty
    /// without a package.
    pub package_name: String,
    /// How the instance takes a stereo input; the default without a package.
    pub input_mode: InputMode,
    /// As [`HeldChain::listened`].
    pub listened: bool,
    pub project: Project,
    pub files: Vec<(String, Vec<u8>)>,
}

/// Why an instance's chain cannot be read, and its tab not opened: for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningError(pub String);

/// The remote tab of the instance that sent `hello` and `package`, empty when the instance has
/// no state yet, named `name` (`Tabs::remote_tab_name`). The package is read in full before
/// anything opens.
pub fn opening(hello: &Hello, package: &[u8], name: String) -> Result<Opening, OpeningError> {
    let held = HeldChain::read(package)?;
    Ok(Opening {
        instance: hello.instance.clone(),
        name,
        package_name: held.name,
        input_mode: held.input_mode,
        listened: held.listened,
        project: held.project,
        files: held.files,
    })
}

/// Where the running application can be found: its port, the token a plugin sends back, and its
/// process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Discovery {
    pub port: u16,
    pub token: String,
    pub process: u32,
}

impl Discovery {
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "port": self.port,
            "token": self.token,
            "process": self.process,
        }))
        .expect("a JSON value always writes")
    }

    pub fn parse(bytes: &[u8]) -> Option<Discovery> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        Some(Discovery {
            port: u16::try_from(value.get("port")?.as_u64()?).ok()?,
            token: value.get("token")?.as_str()?.to_string(),
            process: u32::try_from(value.get("process")?.as_u64()?).ok()?,
        })
    }
}

/// The discovery file both sides agree on when nothing names another, in `local_data`, the
/// folder of the user's local application data. The plugin's `plugin/link.cpp` names the
/// same place.
pub fn discovery_path(local_data: &Path) -> PathBuf {
    local_data.join("Namplivi").join("channel.json")
}

/// The message that gives a linked instance the machine's sound settings, at each change.
pub fn sound_settings(settings: &SoundSettings) -> Value {
    json!({ "type": kind::SOUND_SETTINGS, "id": 0, "settings": settings.to_json() })
}

/// The request that turns the instance's tuner on or off with `settings`.
pub fn tuner_request(on: bool, settings: &TunerSettings) -> Value {
    json!({
        "type": kind::TUNER,
        "on": on,
        "under": settings.under(),
        "wave": settings.wave(),
        "referenceHz": settings.reference_hz(),
        "thresholdCents": settings.threshold_cents(),
        "holdMs": settings.hold_ms(),
        "toneDb": settings.tone_db(),
        "baseDb": settings.base_db(),
        "octaveOneDb": settings.octave_one_db(),
        "octaveTwoDb": settings.octave_two_db(),
    })
}

/// The reading a reply to [`kind::TUNER_POLL`] carries; `None` before a first note.
pub fn tuner_reading(reply: &Value) -> Result<Option<Heard>, String> {
    let reading = reply.get("reading").ok_or("tuner: no reading")?;
    if reading.is_null() {
        return Ok(None);
    }
    let parsed = (|| {
        Some(Heard {
            reading: Reading {
                note: i32::try_from(reading.get("note")?.as_i64()?).ok()?,
                cents: reading.get("cents")?.as_f64()?,
            },
            played: reading.get("played")?.as_u64()?,
            changed: reading.get("changed")?.as_u64()?,
            settled_cents: reading.get("settledCents")?.as_f64()?,
        })
    })();
    parsed
        .map(Some)
        .ok_or_else(|| "tuner: unreadable reading".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{Chain, Node, Processor};
    use crate::parameters;
    use crate::session::Session;
    use crate::tabs::{TabKind, Tabs};
    use crate::text::with_locale;

    fn hello(track: Option<&str>, host: Option<&str>) -> Hello {
        Hello {
            protocol: PROTOCOL,
            token: "secret".into(),
            instance: InstanceId("e5a1".into()),
            track: track.map(str::to_string),
            host: host.map(str::to_string),
            features: 0,
            tuner: false,
            uncorrected: Vec::new(),
        }
    }

    fn package_of(chain: Chain) -> Vec<u8> {
        let project = Project { chain };
        state_package::build(
            &project,
            Path::new(""),
            "Riff",
            &InstanceId("e5a1".into()),
            state_package::InputMode::Average,
            &mut |_, _| unreachable!("no file"),
        )
        .unwrap()
    }

    fn through_the_channel(message: &Message) -> Message {
        let mut bytes = Vec::new();
        write(&mut bytes, message).unwrap();
        read(&mut bytes.as_slice()).unwrap()
    }

    #[test]
    fn an_instance_opens_a_remote_tab_on_the_chain_its_package_holds() {
        with_locale("en", || {
            let mut gain = Node::block_of(Processor::Gain, "Boost");
            let descriptor = parameters::find(&gain, "gain.db").unwrap();
            gain.parameters.set(descriptor, -6.0);
            let mut message = Message::new(hello(Some("Lead"), Some("REAPER")).to_json());
            message.attachment = package_of(Chain::new(vec![gain]).unwrap());
            let received = through_the_channel(&message);
            let Admission::Welcome(hello) = admit(&received, "secret") else {
                panic!("not admitted")
            };
            let mut tabs = Tabs::<()>::new("Untitled", Session::new(Chain::empty()));
            let name = tabs.remote_tab_name(hello.track.as_deref(), hello.host.as_deref(), None);
            let opening = opening(&hello, &received.attachment, name).unwrap();
            let index = tabs.open_remote(
                opening.instance.clone(),
                &opening.name,
                Session::new(opening.project.chain),
            );
            let tab = tabs.get(index).unwrap();
            assert_eq!(tab.name(), "Lead (REAPER)");
            assert_eq!(tab.kind(), &TabKind::Remote(InstanceId("e5a1".into())));
            let roots = tab.session().chain().roots();
            assert_eq!(roots.len(), 1);
            assert_eq!(roots[0].name, "Boost");
            let descriptor = parameters::find(&roots[0], "gain.db").unwrap();
            assert_eq!(roots[0].parameters.value(descriptor), -6.0);
        });
    }

    #[test]
    fn an_instance_without_a_track_name_or_a_state_opens_an_empty_tab_named_by_its_number() {
        with_locale("fr", || {
            let tabs = Tabs::<()>::new("Sans titre", Session::new(Chain::empty()));
            let name = tabs.remote_tab_name(None, Some("REAPER"), None);
            let opening = opening(&hello(None, Some("REAPER")), &[], name).unwrap();
            assert_eq!(opening.name, "Instance 1");
            assert!(opening.project.chain.roots().is_empty());
        });
    }

    #[test]
    fn a_damaged_package_opens_no_tab() {
        let mut package = package_of(Chain::empty());
        let last = package.len() - 1;
        package[last] ^= 0xff;
        with_locale("en", || {
            assert!(opening(&hello(None, None), &package, "Instance 1".into()).is_err())
        });
    }

    #[test]
    fn a_plugin_of_another_protocol_version_is_refused() {
        let mut theirs = hello(None, None);
        theirs.protocol = PROTOCOL + 1;
        let received = through_the_channel(&Message::new(theirs.to_json()));
        assert_eq!(
            admit(&received, "secret"),
            Admission::Refused {
                theirs: PROTOCOL + 1
            }
        );
        let answer = through_the_channel(&refused());
        assert_eq!(answer.kind(), kind::REFUSED);
        assert_eq!(answer.body["protocol"], json!(PROTOCOL));
    }

    #[test]
    fn the_refusal_of_each_side_says_what_to_do_in_every_language_without_a_number() {
        with_locale("en", || {
            assert_eq!(
                refusal_text(PROTOCOL - 1),
                "Your music software uses an older version of the Namplivi plugin. Close it so that the plugin is updated, then open it again. If this message comes back, keep your music software closed and reinstall Namplivi."
            );
            assert_eq!(
                refusal_text(PROTOCOL + 1),
                "This Namplivi application is older than the plugin. Update Namplivi."
            );
        });
        with_locale("fr", || {
            assert_eq!(
                refusal_text(PROTOCOL - 1),
                "Votre logiciel de MAO utilise une ancienne version du plugin Namplivi. Fermez-le pour que le plugin soit mis à jour, puis rouvrez-le. Si ce message revient, gardez votre logiciel de MAO fermé et réinstallez Namplivi."
            );
            assert_eq!(
                refusal_text(PROTOCOL + 1),
                "Cette application Namplivi est plus ancienne que le plugin. Mettez Namplivi à jour."
            );
        });
        let mut said = std::collections::HashSet::new();
        for language in ["en", "fr", "de", "es", "it", "ja", "pt_BR"] {
            with_locale(language, || {
                for theirs in [PROTOCOL - 1, PROTOCOL + 1] {
                    let text = refusal_text(theirs);
                    assert!(
                        !text.contains(|c: char| c.is_numeric()),
                        "{language}: {text}"
                    );
                    assert!(said.insert(text.clone()), "{language}, not its own: {text}");
                }
            });
        }
    }

    #[test]
    fn a_first_message_without_the_token_is_not_answered() {
        let mut stranger = hello(None, None);
        stranger.token = "guess".into();
        assert_eq!(
            admit(&Message::new(stranger.to_json()), "secret"),
            Admission::Intruder
        );
    }
    /// The tuner's request carries every setting the engine needs, what plays under the tone among them;
    /// its reply's reading is the note locked and what is worth telling, or nothing before a note.
    /// Only an instance whose first message says it answers the tuner is asked: a plugin that
    /// predates the request says nothing of it.
    #[test]
    fn a_tuner_request_carries_every_setting_and_only_an_instance_that_says_so_is_asked() {
        let mut settings = TunerSettings::default();
        settings.set(
            crate::tuner::descriptor(crate::parameters::TUNER_UNDER),
            crate::parameters::UNDER_GUITAR,
        );
        let request = through_the_channel(&Message::new(tuner_request(true, &settings)));
        assert_eq!(
            request.body,
            json!({
                "type": "tuner", "on": true, "under": 1, "wave": 1,
                "referenceHz": 440.0, "thresholdCents": 3.0, "holdMs": 100.0,
                "toneDb": -18.0, "baseDb": -12.0, "octaveOneDb": -8.0, "octaveTwoDb": -6.0,
            })
        );
        assert_eq!(tuner_request(false, &settings)["on"], json!(false));

        let reply = json!({ "type": "reply", "id": 3, "ok": true,
            "reading": { "note": 45, "cents": 7.5, "frequency": 110.48, "locks": 2,
                "played": 3, "changed": 1, "settledCents": 8.25 } });
        assert_eq!(
            tuner_reading(&reply),
            Ok(Some(Heard {
                reading: Reading {
                    note: 45,
                    cents: 7.5
                },
                played: 3,
                changed: 1,
                settled_cents: 8.25,
            }))
        );
        let nothing = json!({ "type": "reply", "id": 4, "ok": true, "reading": null });
        assert_eq!(tuner_reading(&nothing), Ok(None));
        assert!(tuner_reading(&json!({ "type": "reply", "id": 5, "ok": true })).is_err());

        let mut answering = hello(None, None);
        answering.tuner = true;
        let Admission::Welcome(received) = admit(
            &through_the_channel(&Message::new(answering.to_json())),
            "secret",
        ) else {
            panic!("not admitted")
        };
        assert!(received.tuner);
        let mut older = answering.to_json();
        older.as_object_mut().unwrap().remove("tuner");
        let Admission::Welcome(received) = admit(&Message::new(older), "secret") else {
            panic!("not admitted")
        };
        assert!(!received.tuner, "a first message without the field");
    }
}
