//! The NAM model of a block: which file it plays, what that file says about itself, and the rule
//! that keeps a model at its own sample rate. Run at another rate, a model does not fail: it just
//! sounds slightly wrong, which nobody may notice. The chain runs at `CHAIN_SAMPLE_RATE` whatever
//! the device's rate, behind the engine's resampling boundary, so only that rate is admitted.
//!
//! Reading a `.nam` file is the application's business; what is decided from it lives here.

use crate::chain_details::ChainInfo;
use crate::impulse::ImpulseResponseAsset;
use crate::presets::PresetInfo;
use crate::text::{fill, t};

/// The rate every block of the chain runs at, whatever the device's.
pub const CHAIN_SAMPLE_RATE: u32 = 48_000;

/// The most sizes a model container may offer, as the engine accepts them.
pub const MAX_SIZES: usize = 16;

/// What a block remembers of its model: the file, its content's fingerprint, and the sample rate
/// the user agreed to try when the file does not say its own. The engine checks the fingerprint
/// again when it loads the file, so a file changed since it was chosen is refused.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelAsset {
    pub path: String,
    /// SHA-256 of the file's content, in lower-case hexadecimal.
    pub sha256: String,
    /// Only for a file that declares no sample rate, and only the rate the user agreed to.
    pub assumed_sample_rate: Option<u32>,
    /// The size chosen inside a container, always named for one; `None` for an ordinary model.
    /// The engine loads that size and never changes it while the sound plays.
    pub submodel: Option<u8>,
}

/// One size inside a container: what it costs, and what it declares, completed by what the
/// container declares for all of its sizes. The last size of a container is its largest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelSize {
    /// How many weights it has: what it costs to compute.
    pub weights: usize,
    pub sample_rate: Option<f64>,
    pub name: Option<String>,
    pub author: Option<String>,
    pub architecture: Option<String>,
    pub format_version: Option<String>,
    pub loudness_db: Option<f64>,
    pub input_level_dbu: Option<f64>,
    pub output_level_dbu: Option<f64>,
    /// The kind of gear captured, as the file writes it, even outside NAM's own list.
    pub gear_type: Option<String>,
}

/// What a `.nam` file says about itself. What it does not say is `None`, shown as unknown, never
/// replaced by an assumed value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelInfo {
    pub path: String,
    pub sha256: String,
    pub sample_rate: Option<f64>,
    pub name: Option<String>,
    pub author: Option<String>,
    pub architecture: Option<String>,
    pub format_version: Option<String>,
    pub loudness_db: Option<f64>,
    pub input_level_dbu: Option<f64>,
    pub output_level_dbu: Option<f64>,
    /// The kind of gear captured, as the file writes it, even outside NAM's own list.
    pub gear_type: Option<String>,
    /// Every size a container offers; empty for an ordinary model.
    pub sizes: Vec<ModelSize>,
    /// The size of a container these facts are those of; `None` for an ordinary model.
    pub submodel: Option<u8>,
}

/// The output mode a model starts in when the user has not chosen one: Raw for a pedal, whose
/// level the amplifier after it expects as it is; Normalized for every other gear type, one outside
/// NAM's list, or none.
pub fn starting_output_mode(gear_type: Option<&str>) -> f64 {
    if gear_type == Some("pedal") {
        crate::parameters::RAW
    } else {
        crate::parameters::NORMALIZED
    }
}

/// Whether a model may play in the chain.
#[derive(Clone, Debug, PartialEq)]
pub enum Admission {
    /// The model may play: the asset the block takes.
    Admitted(ModelAsset),
    /// The file declares no rate and the user has not agreed to the chain's yet for this content.
    NeedsConsent { chain_rate: u32 },
    /// The file declares another rate than the chain's: refused.
    Refused { model_rate: f64 },
}

/// The file the user's agreements (`Consents`) are kept in, in the data folder
/// (`launch::data_folder`), so that they hold from one run to the next.
pub const CONSENTS_FILE_NAME: &str = "consents.txt";

/// The user's agreements to try a file of unknown rate, each for one content and one rate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Consents {
    granted: Vec<(String, u32)>,
}

impl Consents {
    /// The agreements kept in `path`, one `<sha256> <rate>` line each, and a text for the log for
    /// each line that is not one; no agreement when there is no file yet. Such a line is ignored
    /// rather than guessed: an agreement read wrong would let a model play at a rate the user
    /// never accepted.
    pub fn read(path: &std::path::Path) -> std::io::Result<(Consents, Vec<String>)> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        let mut consents = Consents::default();
        let mut ignored = Vec::new();
        for (number, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
            // Invalid UTF-8 becomes a character that no agreement holds.
            let line = String::from_utf8_lossy(line);
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let agreement = match line.split_whitespace().collect::<Vec<_>>()[..] {
                [hash, rate] if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) => {
                    rate.parse::<u32>().ok().map(|rate| (hash, rate))
                }
                _ => None,
            };
            match agreement {
                Some((hash, rate)) => consents.grant(hash, rate),
                None => ignored.push(format!(
                    "{}: line {} is not an agreement: {line:?}",
                    path.display(),
                    number + 1
                )),
            }
        }
        Ok((consents, ignored))
    }

    /// Adds the agreements to those `path` keeps, creating its folder. A file that cannot be read
    /// is left as it is, and the error returned: writing would erase agreements this run does not
    /// know. The file is replaced whole, through a file beside it, so that a run stopped while
    /// writing leaves the previous agreements.
    pub fn write(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let (mut kept, _) = Consents::read(path)?;
        for (hash, rate) in &self.granted {
            kept.grant(hash, *rate);
        }
        let text: String = kept
            .granted
            .iter()
            .map(|(hash, rate)| format!("{hash} {rate}\n"))
            .collect();
        let mut beside = path.as_os_str().to_owned();
        beside.push(".new");
        std::fs::write(&beside, text)?;
        std::fs::rename(&beside, path)
    }

    pub fn grant(&mut self, sha256: &str, rate: u32) {
        if !self.has(sha256, rate) {
            self.granted.push((sha256.to_lowercase(), rate));
        }
    }

    pub fn has(&self, sha256: &str, rate: u32) -> bool {
        self.granted
            .iter()
            .any(|(hash, granted)| *granted == rate && hash.eq_ignore_ascii_case(sha256))
    }
}

impl ModelInfo {
    /// Whether this model may play in the chain, at `CHAIN_SAMPLE_RATE`.
    pub fn admit(&self, consents: &Consents) -> Admission {
        let chain_rate = CHAIN_SAMPLE_RATE;
        let asset = |assumed| ModelAsset {
            path: self.path.clone(),
            sha256: self.sha256.clone(),
            assumed_sample_rate: assumed,
            submodel: self.submodel,
        };
        match self.sample_rate {
            Some(rate) if rate == f64::from(chain_rate) => Admission::Admitted(asset(None)),
            Some(model_rate) => Admission::Refused { model_rate },
            None if consents.has(&self.sha256, chain_rate) => {
                Admission::Admitted(asset(Some(chain_rate)))
            }
            None => Admission::NeedsConsent { chain_rate },
        }
    }

    /// The details the model browser shows, one fact per line; what the file does not say reads
    /// "Unknown".
    pub fn details(&self) -> String {
        let unknown = || t("Unknown");
        let text = |value: &Option<String>| value.clone().unwrap_or_else(unknown);
        let number = |value: Option<f64>, unit: &str| {
            value.map_or_else(unknown, |v| format!("{} {unit}", decimal(v)))
        };
        let size = self.size_label();
        fill(
            &t(
                "File: {0}\nName: {1}\nAuthor: {2}\nGear type: {3}\nArchitecture: {4}\nFormat version: {5}\nSize: {6}\nExpected sample rate: {7}\nDeclared loudness: {8}\nDeclared input level: {9}\nDeclared output level: {10}\nSHA-256 fingerprint: {11}",
            ),
            &[
                &self.path,
                &text(&self.name),
                &text(&self.author),
                &self.gear_type.as_deref().map_or_else(unknown, gear_label),
                &text(&self.architecture),
                &text(&self.format_version),
                &size,
                &number(self.sample_rate, "Hz"),
                &number(self.loudness_db, "dB"),
                &number(self.input_level_dbu, "dBu"),
                &number(self.output_level_dbu, "dBu"),
                &self.sha256,
            ],
        )
    }

    /// The size the browser offers first: the one these facts are those of, else the largest.
    /// `None` for an ordinary model.
    pub fn default_size(&self) -> Option<usize> {
        let last = self.sizes.len().checked_sub(1)?;
        Some(self.submodel.map_or(last, usize::from).min(last))
    }

    /// The same file, its facts those of the size at `index`; `None` when it has no such size.
    pub fn at_size(&self, index: usize) -> Option<ModelInfo> {
        let size = self.sizes.get(index)?;
        Some(ModelInfo {
            path: self.path.clone(),
            sha256: self.sha256.clone(),
            sample_rate: size.sample_rate,
            name: size.name.clone(),
            author: size.author.clone(),
            architecture: size.architecture.clone(),
            format_version: size.format_version.clone(),
            loudness_db: size.loudness_db,
            input_level_dbu: size.input_level_dbu,
            output_level_dbu: size.output_level_dbu,
            gear_type: size.gear_type.clone(),
            sizes: self.sizes.clone(),
            submodel: Some(u8::try_from(index).ok()?),
        })
    }

    /// The size these facts are those of, as the browser's size list names it.
    pub fn size_label(&self) -> String {
        match self.default_size() {
            Some(index) => {
                let count = self.sizes.len();
                let template = if index + 1 == count {
                    t("Size {0} of {1} — the largest, {2} weights")
                } else {
                    t("Size {0} of {1} — reduced, {2} weights")
                };
                fill(
                    &template,
                    &[
                        &(index + 1).to_string(),
                        &count.to_string(),
                        &grouped(self.sizes[index].weights),
                    ],
                )
            }
            None => t("Single size"),
        }
    }
}

/// The name of a gear type in the interface's language when it is one of NAM's own; any other
/// value as the file writes it.
fn gear_label(gear_type: &str) -> String {
    match gear_type {
        "amp" => t("Amp"),
        "pedal" => t("Pedal"),
        "pedal_amp" => t("Pedal and amp"),
        "amp_cab" => t("Amp and cabinet"),
        "amp_pedal_cab" => t("Amp, pedal and cabinet"),
        "preamp" => t("Preamp"),
        "studio" => t("Studio"),
        other => other.to_string(),
    }
}

/// A whole number with its thousands grouped as the interface's language writes them.
fn grouped(value: usize) -> String {
    let digits = value.to_string();
    let head = digits.len() % 3;
    let mut groups = Vec::new();
    if head > 0 {
        groups.push(&digits[..head]);
    }
    groups.extend((head..digits.len()).step_by(3).map(|i| &digits[i..i + 3]));
    groups
        .into_iter()
        .map(str::to_string)
        // TRANSLATORS: A whole number's thousands: {0} is what comes before, {1} the next three
        // digits. Write the thousands separator of the language.
        .reduce(|whole, group| fill(&t("{0},{1}"), &[&whole, &group]))
        .unwrap_or_default()
}

/// `value` as the interface's language writes a number: 48000, 44100, -18,5 in French.
pub fn decimal(value: f64) -> String {
    let written = format!("{value}");
    match written.split_once('.') {
        // TRANSLATORS: A decimal number: {0} is the whole part, {1} the fraction. Write the decimal
        // separator of the language.
        Some((whole, fraction)) => fill(&t("{0}.{1}"), &[whole, fraction]),
        None => written,
    }
}

/// The answer to taking a delay's loop model off.
pub fn loop_model_removed_text() -> String {
    t("Loop model removed.")
}

/// What the application says once a model is chosen for a block; `sizes` is how many its file
/// offers, the chosen one said when there is a choice.
pub fn chosen_text(
    file_name: &str,
    asset: &ModelAsset,
    declared: Option<f64>,
    sizes: usize,
) -> String {
    let rate = match (declared, asset.assumed_sample_rate) {
        (Some(rate), _) => fill(&t("Declared sample rate: {0} Hz."), &[&decimal(rate)]),
        (None, Some(rate)) => fill(&t("Assumed sample rate: {0} Hz."), &[&rate.to_string()]),
        (None, None) => String::new(),
    };
    let mut text = fill(&t("Model set on the block: {0}. {1}"), &[file_name, &rate])
        .trim_end()
        .to_string();
    if let Some(size) = asset.submodel.filter(|_| sizes > 1) {
        text.push(' ');
        text.push_str(&fill(
            &t("Size {0} of {1}."),
            &[&(usize::from(size) + 1).to_string(), &sizes.to_string()],
        ));
    }
    text
}

/// The question asked before a file of unknown rate is tried at `rate`.
pub fn consent_question(rate: u32) -> String {
    fill(
        &t(
            "This model does not declare its sample rate. Try it at {0} Hz? This agreement is remembered only for this content and this sample rate.",
        ),
        &[&rate.to_string()],
    )
}

/// The question asked before a chain that plays the model `name`, of unknown rate, opens: its author
/// agreed to `rate`, this user did not yet.
pub fn chain_consent_question(name: &str, rate: u32) -> String {
    fill(
        &t(
            "This chain plays the model {0}, which does not declare its sample rate. Try it at {1} Hz? This agreement is remembered only for this content and this sample rate. Without it, the chain is not opened.",
        ),
        &[name, &rate.to_string()],
    )
}

/// Why a model of another rate than the chain's is refused.
pub fn refusal_text(model_rate: f64) -> String {
    fill(
        &t(
            "This model declares {0} Hz. It is not loaded: the chain runs at {1} Hz and a model never plays at another sample rate than its own.",
        ),
        &[&decimal(model_rate), &CHAIN_SAMPLE_RATE.to_string()],
    )
}

/// What a file the browser found says about itself: a model's metadata, an impulse response's
/// sound, a project's chain, or a block preset.
#[derive(Clone, Debug, PartialEq)]
pub enum Facts {
    Model(ModelInfo),
    Response(ImpulseResponseAsset),
    Chain(ChainInfo),
    Preset(PresetInfo),
}

impl Facts {
    pub fn details(&self) -> String {
        match self {
            Facts::Model(info) => info.details(),
            Facts::Response(asset) => crate::impulse::details(asset),
            Facts::Chain(chain) => chain.details(),
            Facts::Preset(preset) => preset.details(),
        }
    }

    pub fn model(&self) -> Option<&ModelInfo> {
        match self {
            Facts::Model(info) => Some(info),
            Facts::Response(_) | Facts::Chain(_) | Facts::Preset(_) => None,
        }
    }

    pub fn path(&self) -> &str {
        match self {
            Facts::Model(info) => &info.path,
            Facts::Response(asset) => &asset.path,
            Facts::Chain(chain) => &chain.path,
            Facts::Preset(preset) => &preset.path,
        }
    }
}

/// One file the browser found: its path relative to the chosen folder, with the folders it sits
/// in, and what the file says, or why it could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogEntry {
    /// `Tone folder\model.nam`, with the system's separator: what leads to the file.
    pub relative: String,
    pub info: Result<Facts, String>,
}

impl CatalogEntry {
    /// The line the list shows, its folders separated by `/` on every system.
    pub fn label(&self) -> String {
        match &self.info {
            Ok(_) => self.shown(),
            Err(_) => fill(&t("{0} — unreadable file"), &[&self.shown()]),
        }
    }

    /// `relative` as it is shown. A `\` in a Mac file's name is no separator: it stays.
    fn shown(&self) -> String {
        self.relative.replace(std::path::MAIN_SEPARATOR, "/")
    }

    /// The details pane's text.
    pub fn details(&self) -> String {
        match &self.info {
            Ok(info) => info.details(),
            Err(error) => fill(&t("Unreadable file\n{0}\n{1}"), &[&self.shown(), error]),
        }
    }

    /// Whether `query` finds this entry: every word of it, ignoring case and accents, in the
    /// relative path (folder names included) or the details. `/` and `\` find each other.
    pub fn matches(&self, query: &str) -> bool {
        let compared = |text: &str| fold(text).replace('\\', "/");
        let haystack = compared(&format!("{}\n{}", self.label(), self.details()));
        query
            .split_whitespace()
            .all(|word| haystack.contains(&compared(word)))
    }
}

/// Lower case, without the accents of the Latin letters listed here: what search compares.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
            'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
            'ŕ' | 'ř' => 'r',
            'ś' | 'ŝ' | 'ş' | 'š' => 's',
            'ţ' | 'ť' => 't',
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .collect()
}

/// The entries `query` finds, in catalogue order.
pub fn search<'a>(catalog: &'a [CatalogEntry], query: &str) -> Vec<&'a CatalogEntry> {
    catalog.iter().filter(|e| e.matches(query)).collect()
}

/// The line above the list: how many models match, or that there are none.
pub fn count_text(matches: usize) -> String {
    listed_text(matches, &t("Models: {0} results"))
}

/// The line above the list of impulse responses, as [`count_text`] says it of models.
pub fn response_count_text(matches: usize) -> String {
    listed_text(matches, &t("Impulse responses: {0} results"))
}

/// The line above the list of chains, as [`count_text`] says it of models.
pub fn chain_count_text(matches: usize) -> String {
    listed_text(matches, &t("Chains: {0} results"))
}

/// The line above the list of presets, as [`count_text`] says it of models.
pub fn preset_count_text(matches: usize) -> String {
    listed_text(matches, &t("Presets: {0} results"))
}

fn listed_text(matches: usize, found: &str) -> String {
    if matches == 0 {
        t("No results. Change the search.")
    } else {
        fill(found, &[&matches.to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::with_locale;

    fn info(rate: Option<f64>) -> ModelInfo {
        ModelInfo {
            path: "C:\\models\\amp.nam".into(),
            sha256: "ab".repeat(32),
            sample_rate: rate,
            ..ModelInfo::default()
        }
    }

    #[test]
    fn a_48_khz_model_is_admitted_as_it_is() {
        assert_eq!(
            info(Some(48_000.0)).admit(&Consents::default()),
            Admission::Admitted(ModelAsset {
                path: "C:\\models\\amp.nam".into(),
                sha256: "ab".repeat(32),
                assumed_sample_rate: None,
                submodel: None,
            })
        );
    }

    #[test]
    fn a_model_of_any_other_known_rate_is_refused_even_with_consent() {
        let mut consents = Consents::default();
        consents.grant(&"ab".repeat(32), 44_100);
        consents.grant(&"ab".repeat(32), CHAIN_SAMPLE_RATE);
        for rate in [44_100.0, 88_200.0, 96_000.0] {
            assert_eq!(
                info(Some(rate)).admit(&consents),
                Admission::Refused { model_rate: rate }
            );
        }
    }

    #[test]
    fn an_unknown_rate_needs_consent_for_that_content_at_the_chains_rate() {
        let model = info(None);
        let mut consents = Consents::default();
        assert_eq!(
            model.admit(&consents),
            Admission::NeedsConsent {
                chain_rate: CHAIN_SAMPLE_RATE
            }
        );
        // An agreement given at another rate is not one for the chain's.
        consents.grant(&"AB".repeat(32), 44_100);
        assert!(matches!(
            model.admit(&consents),
            Admission::NeedsConsent { .. }
        ));
        consents.grant(&"AB".repeat(32), 48_000);
        let Admission::Admitted(asset) = model.admit(&consents) else {
            panic!("consented")
        };
        assert_eq!(asset.assumed_sample_rate, Some(48_000));
        let changed = ModelInfo {
            sha256: "cd".repeat(32),
            ..model
        };
        assert_eq!(
            changed.admit(&consents),
            Admission::NeedsConsent {
                chain_rate: CHAIN_SAMPLE_RATE
            }
        );
    }

    fn consents_file(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("namplivi-consents-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("Namplivi").join(CONSENTS_FILE_NAME)
    }

    #[test]
    fn agreements_written_are_read_back_by_the_next_run() {
        let path = consents_file("round-trip");
        // No file yet: a first run, which has agreed to nothing.
        let (mut consents, _) = Consents::read(&path).expect("no agreement yet");
        assert_eq!(consents, Consents::default());
        consents.grant(&"AB".repeat(32), CHAIN_SAMPLE_RATE);
        consents.grant(&"cd".repeat(32), 44_100);
        consents.write(&path).expect("written, its folder created");

        let (read, _) = Consents::read(&path).expect("read back");
        assert!(read.has(&"ab".repeat(32), CHAIN_SAMPLE_RATE));
        assert!(read.has(&"cd".repeat(32), 44_100));
        assert!(!read.has(&"cd".repeat(32), CHAIN_SAMPLE_RATE));
        assert!(!read.has(&"ef".repeat(32), CHAIN_SAMPLE_RATE));
        // What the next run admits is what this one did: the content, not the path, decides.
        let elsewhere = ModelInfo {
            path: "D:\\copies\\renamed.nam".into(),
            ..info(None)
        };
        assert!(matches!(
            elsewhere.admit(&read),
            Admission::Admitted(ModelAsset {
                assumed_sample_rate: Some(CHAIN_SAMPLE_RATE),
                ..
            })
        ));
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn a_damaged_agreement_line_costs_only_itself_and_the_next_agreement_keeps_the_others() {
        let path = consents_file("damaged");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let [before, after, new] = ["ab", "cd", "ef"].map(|byte| byte.repeat(32));
        for damaged in [
            format!("{} 48000", "ab".repeat(31)).into_bytes(),
            format!("{} quarante-huit", "12".repeat(32)).into_bytes(),
            "12".repeat(32).into_bytes(),
            format!("{} 48000 de trop", "12".repeat(32)).into_bytes(),
            [b"12".repeat(31).as_slice(), b"\xff\xfe 48000"].concat(),
        ] {
            let file = [
                format!("{before} 48000\r\n").as_bytes(),
                &damaged,
                format!("\n\n{after} 44100\n").as_bytes(),
            ]
            .concat();
            std::fs::write(&path, &file).unwrap();
            let case = String::from_utf8_lossy(&damaged).into_owned();

            let (mut consents, ignored) = Consents::read(&path).expect(&case);
            assert!(consents.has(&before, 48_000), "{case}");
            assert!(consents.has(&after, 44_100), "{case}");
            assert_eq!(ignored.len(), 1, "{case}: {ignored:?}");
            let place = format!("{}: line 2 ", path.display());
            assert!(ignored[0].starts_with(&place), "{}", ignored[0]);

            consents.grant(&new, 48_000);
            consents.write(&path).expect(&case);
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                format!("{before} 48000\n{after} 44100\n{new} 48000\n"),
                "{case}"
            );
        }
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn an_agreements_file_that_cannot_be_read_is_not_written_over() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_DELETE: u32 = 4;
        let path = consents_file("unreadable");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let [kept, new] = ["ab", "cd"].map(|byte| byte.repeat(32));
        std::fs::write(&path, format!("{kept} 48000\n")).unwrap();
        // Another program holds the file: it cannot be read, yet it can be replaced.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_DELETE)
            .open(&path)
            .unwrap();
        assert!(Consents::read(&path).is_err());
        let mut consents = Consents::default();
        consents.grant(&new, 48_000);
        assert!(consents.write(&path).is_err());
        drop(held);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            format!("{kept} 48000\n")
        );

        // Readable again, it gets the agreements of this run beside its own.
        consents.write(&path).expect("written");
        let (read, _) = Consents::read(&path).expect("read back");
        assert!(read.has(&kept, 48_000));
        assert!(read.has(&new, 48_000));
        let _ = std::fs::remove_dir_all(path.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn the_refusal_says_the_chain_runs_at_48_khz() {
        assert_eq!(
            with_locale("en", || refusal_text(44_100.0)),
            "This model declares 44100 Hz. It is not loaded: the chain runs at 48000 Hz and a model never plays at another sample rate than its own."
        );
    }

    #[test]
    fn what_the_file_does_not_say_is_shown_unknown() {
        let details = with_locale("en", || {
            ModelInfo {
                name: Some("Plexi".into()),
                loudness_db: Some(-18.5),
                ..info(None)
            }
            .details()
        });
        assert!(details.contains("Name: Plexi\n"), "{details}");
        assert!(details.contains("Author: Unknown\n"), "{details}");
        assert!(
            details.contains("Expected sample rate: Unknown\n"),
            "{details}"
        );
        assert!(
            details.contains("Declared loudness: -18.5 dB\n"),
            "{details}"
        );
        assert!(
            details.contains("Declared input level: Unknown\n"),
            "{details}"
        );
        assert!(details.contains("Size: Single size\n"), "{details}");
        with_locale("fr", || {
            let details = ModelInfo {
                loudness_db: Some(-18.5),
                sample_rate: Some(48_000.0),
                ..info(None)
            }
            .details();
            assert!(details.contains("Auteur : Inconnu\n"), "{details}");
            assert!(details.contains("-18,5 dB"), "{details}");
            assert!(details.contains("48000 Hz"), "{details}");
        });
    }

    #[test]
    fn the_details_name_the_gear_type_translated_raw_when_unofficial_unknown_when_absent() {
        let gear = |gear: Option<&str>| {
            ModelInfo {
                gear_type: gear.map(str::to_string),
                ..info(None)
            }
            .details()
        };
        with_locale("en", || {
            for (value, shown) in [
                (Some("amp"), "Amp"),
                (Some("pedal"), "Pedal"),
                (Some("pedal_amp"), "Pedal and amp"),
                (Some("amp_cab"), "Amp and cabinet"),
                (Some("amp_pedal_cab"), "Amp, pedal and cabinet"),
                (Some("preamp"), "Preamp"),
                (Some("studio"), "Studio"),
                (Some("full-rig"), "full-rig"),
                (None, "Unknown"),
            ] {
                let details = gear(value);
                assert!(
                    details.contains(&format!("\nAuthor: Unknown\nGear type: {shown}\n")),
                    "{details}"
                );
            }
        });
        with_locale("fr", || {
            for (value, shown) in [
                (Some("amp"), "Ampli"),
                (Some("pedal"), "Pédale"),
                (Some("pedal_amp"), "Pédale et ampli"),
                (Some("amp_cab"), "Ampli et baffle"),
                (Some("amp_pedal_cab"), "Ampli, pédale et baffle"),
                (Some("preamp"), "Préampli"),
                (Some("studio"), "Studio"),
                (Some("full-rig"), "full-rig"),
                (None, "Inconnu"),
            ] {
                let details = gear(value);
                assert!(
                    details.contains(&format!("Type de matériel : {shown}\n")),
                    "{details}"
                );
            }
        });
    }

    /// A container of two sizes read at its largest, as the file reader gives it.
    fn container() -> ModelInfo {
        let reduced = ModelSize {
            weights: 1234,
            sample_rate: Some(48_000.0),
            architecture: Some("WaveNet".into()),
            loudness_db: Some(-24.5),
            ..ModelSize::default()
        };
        let largest = ModelSize {
            weights: 12_345,
            sample_rate: Some(48_000.0),
            architecture: Some("WaveNet".into()),
            loudness_db: Some(-26.5),
            ..ModelSize::default()
        };
        ModelInfo {
            loudness_db: Some(-26.5),
            architecture: Some("WaveNet".into()),
            sizes: vec![reduced, largest],
            submodel: Some(1),
            ..info(Some(48_000.0))
        }
    }

    #[test]
    fn a_container_is_offered_at_its_largest_size_and_each_size_says_its_own_facts() {
        let model = container();
        assert_eq!(model.default_size(), Some(1));
        let reduced = model.at_size(0).expect("a size of the file");
        assert_eq!(reduced.submodel, Some(0));
        assert_eq!(reduced.loudness_db, Some(-24.5));
        assert_eq!(reduced.sizes.len(), 2);
        assert_eq!(model.at_size(1).unwrap().loudness_db, Some(-26.5));
        assert_eq!(model.at_size(2), None);
        let ordinary = info(Some(48_000.0));
        assert_eq!(ordinary.default_size(), None);
        assert_eq!(ordinary.at_size(0), None);
    }

    #[test]
    fn the_chosen_size_goes_into_the_blocks_asset() {
        let consents = Consents::default();
        let Admission::Admitted(asset) = container().at_size(0).unwrap().admit(&consents) else {
            panic!("admitted")
        };
        assert_eq!(asset.submodel, Some(0));
        let Admission::Admitted(asset) = container().admit(&consents) else {
            panic!("admitted")
        };
        assert_eq!(asset.submodel, Some(1));
        let Admission::Admitted(asset) = info(Some(48_000.0)).admit(&consents) else {
            panic!("admitted")
        };
        assert_eq!(asset.submodel, None);
    }

    #[test]
    fn a_size_is_named_by_its_rank_its_power_and_its_weights() {
        with_locale("en", || {
            let model = container();
            assert_eq!(
                model.size_label(),
                "Size 2 of 2 — the largest, 12,345 weights"
            );
            assert_eq!(
                model.at_size(0).unwrap().size_label(),
                "Size 1 of 2 — reduced, 1,234 weights"
            );
            assert!(
                model
                    .at_size(0)
                    .unwrap()
                    .details()
                    .contains("Size: Size 1 of 2 — reduced, 1,234 weights\n")
            );
            assert!(
                model
                    .at_size(0)
                    .unwrap()
                    .details()
                    .contains("Declared loudness: -24.5 dB\n")
            );
            assert_eq!(info(None).size_label(), "Single size");
        });
        with_locale("fr", || {
            assert_eq!(
                container().size_label(),
                "Taille 2 sur 2 — la plus puissante, 12\u{a0}345 poids"
            );
            assert_eq!(
                container().at_size(0).unwrap().size_label(),
                "Taille 1 sur 2 — allégée, 1\u{a0}234 poids"
            );
        });
    }

    #[test]
    fn the_chosen_size_is_said_with_the_model() {
        with_locale("en", || {
            let asset = ModelAsset {
                path: "c.nam".into(),
                sha256: String::new(),
                assumed_sample_rate: None,
                submodel: Some(0),
            };
            assert_eq!(
                chosen_text("c.nam", &asset, Some(48_000.0), 2),
                "Model set on the block: c.nam. Declared sample rate: 48000 Hz. Size 1 of 2."
            );
        });
    }

    fn entry(relative: &str, name: Option<&str>) -> CatalogEntry {
        CatalogEntry {
            relative: relative.into(),
            info: Ok(Facts::Model(ModelInfo {
                name: name.map(str::to_string),
                ..info(Some(48_000.0))
            })),
        }
    }

    #[test]
    fn a_file_in_a_subfolder_is_listed_with_slashes_and_found_by_either_separator() {
        with_locale("en", || {
            let system = |parts: &[&str]| parts.join(std::path::MAIN_SEPARATOR_STR);
            let readable = entry(&system(&["Marshall", "Plexi", "crunch.nam"]), None);
            let broken = CatalogEntry {
                relative: system(&["Marshall", "broken.nam"]),
                info: Err("Missing required NAM fields.".into()),
            };
            assert_eq!(readable.label(), "Marshall/Plexi/crunch.nam");
            assert_eq!(broken.label(), "Marshall/broken.nam — unreadable file");
            for query in ["plexi/crunch", r"plexi\crunch", r"MARSHALL\plexi/"] {
                assert!(readable.matches(query), "{query}");
                assert!(!broken.matches(query), "{query}");
            }
        });
    }

    #[test]
    fn search_finds_a_model_by_its_folder_name_its_metadata_every_word_any_accent() {
        with_locale(
            "en",
            search_finds_a_model_by_its_folder_name_its_metadata_every_word_any_accent_in_english,
        );
    }

    fn search_finds_a_model_by_its_folder_name_its_metadata_every_word_any_accent_in_english() {
        let catalog = [
            entry("Marshall Plexi\\crunch.nam", None),
            entry("Marshall Plexi\\lead.nam", None),
            entry("fender.nam", Some("Twin Réverb")),
            CatalogEntry {
                relative: "broken.nam".into(),
                info: Err("Missing required NAM fields.".into()),
            },
        ];
        let found = |query: &str| -> Vec<&str> {
            search(&catalog, query)
                .iter()
                .map(|e| e.relative.as_str())
                .collect()
        };
        assert_eq!(
            found("plexi"),
            ["Marshall Plexi\\crunch.nam", "Marshall Plexi\\lead.nam"]
        );
        assert_eq!(found("PLEXI lead"), ["Marshall Plexi\\lead.nam"]);
        assert_eq!(found("reverb twin"), ["fender.nam"]);
        assert_eq!(found("unreadable"), ["broken.nam"]);
        assert_eq!(found("").len(), 4);
        assert!(found("plexi twin").is_empty());
        assert_eq!(catalog[3].label(), "broken.nam — unreadable file");
    }

    #[test]
    fn the_count_line_says_none_or_how_many() {
        with_locale("en", the_count_line_says_none_or_how_many_in_english);
    }

    fn the_count_line_says_none_or_how_many_in_english() {
        assert_eq!(count_text(0), "No results. Change the search.");
        assert_eq!(count_text(3), "Models: 3 results");
        assert_eq!(count_text(1200), "Models: 1200 results");
        assert_eq!(response_count_text(2), "Impulse responses: 2 results");
    }

    #[test]
    fn the_chosen_model_is_said_with_its_rate_declared_or_assumed() {
        with_locale(
            "en",
            the_chosen_model_is_said_with_its_rate_declared_or_assumed_in_english,
        );
    }

    fn the_chosen_model_is_said_with_its_rate_declared_or_assumed_in_english() {
        let asset = ModelAsset {
            path: "x".into(),
            sha256: String::new(),
            assumed_sample_rate: None,
            submodel: None,
        };
        assert_eq!(
            chosen_text("amp.nam", &asset, Some(48_000.0), 0),
            "Model set on the block: amp.nam. Declared sample rate: 48000 Hz."
        );
        let assumed = ModelAsset {
            assumed_sample_rate: Some(44_100),
            ..asset
        };
        assert_eq!(
            chosen_text("amp.nam", &assumed, None, 0),
            "Model set on the block: amp.nam. Assumed sample rate: 44100 Hz."
        );
    }
}
