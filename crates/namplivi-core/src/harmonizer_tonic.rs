//! "Set the tonic by playing a note": the note the selected harmonizer recognizes while the user
//! plays one becomes its tonic, in one undo step. The engine names the note at the block's own
//! reference pitch.

use crate::chain::{Chain, Node, NodeId, NodeKind, Processor};
use crate::parameters::HARMONIZER_TONIC;
use crate::session::{ParameterAddress, Session};
use crate::text::{fill, t};
use crate::tuner::pitch_class_name;

/// A note recognized this long without a break is the one played: the attack and a string still
/// ringing from before pass in less.
pub const HELD_MS: u64 = 300;
/// The listening gives up after this long without such a note.
pub const GIVE_UP_MS: u64 = 10_000;

/// Where the listening is after a reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Listening,
    /// The note held, a MIDI number.
    Heard(i32),
    GaveUp,
}

/// One listening, fed with the note the harmonizer recognizes at each reading.
#[derive(Debug)]
pub struct TonicListening {
    started: u64,
    /// The note recognized at the last readings, and since when.
    held: Option<(i32, u64)>,
}

impl TonicListening {
    /// A listening that starts at `now`, in milliseconds.
    pub fn new(now: u64) -> TonicListening {
        TonicListening {
            started: now,
            held: None,
        }
    }

    /// Takes the note recognized at `now`, `None` for none.
    pub fn read(&mut self, now: u64, note: Option<i32>) -> Progress {
        self.held = match (self.held, note) {
            (Some((held, since)), Some(note)) if held == note => Some((held, since)),
            (_, Some(note)) => Some((note, now)),
            (_, None) => None,
        };
        match self.held {
            Some((note, since)) if now.saturating_sub(since) >= HELD_MS => Progress::Heard(note),
            _ if now.saturating_sub(self.started) >= GIVE_UP_MS => Progress::GaveUp,
            _ => Progress::Listening,
        }
    }
}

/// Whether `node` is a harmonizer block, the only kind the command acts on.
pub fn is_harmonizer(node: &Node) -> bool {
    node.kind == NodeKind::Block && node.processor == Processor::Harmonizer
}

/// The harmonizer selected in `session`, if a harmonizer is.
pub fn selected(session: &Session) -> Option<&Node> {
    session.selected().filter(|n| is_harmonizer(n))
}

/// Whether `id` is bypassed, by itself or by the lane or the section that holds it: it then
/// recognizes nothing.
pub fn bypassed(chain: &Chain, id: NodeId) -> bool {
    let mut at = Some(id);
    while let Some(id) = at {
        if chain.node(id).is_none_or(|n| n.bypassed) {
            return true;
        }
        at = chain.locate(id).and_then(|l| l.parent);
    }
    false
}

/// Gives the harmonizer `block` the tonic of `note`, a MIDI number, in one undo step, the selection
/// kept; what is said then. `None` when the block is no longer a harmonizer of the chain.
pub fn set(session: &mut Session, block: NodeId, note: i32) -> Option<String> {
    if !session.chain().node(block).is_some_and(is_harmonizer) {
        return None;
    }
    let tonic = note.rem_euclid(12);
    let address = ParameterAddress {
        node: block,
        id: HARMONIZER_TONIC,
    };
    session.set_parameter(address, f64::from(tonic)).ok()?;
    Some(fill(&t("Tonic: {0}."), &[&pitch_class_name(tonic)]))
}

/// What the command asks as it starts listening.
pub fn ask_text() -> String {
    t("Play a note.")
}

/// What it says when no note was recognized long enough.
pub fn none_text() -> String {
    t("No note recognized: the tonic is unchanged. Play one note alone and let it ring.")
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::parameters;
    use crate::text::with_locale;

    fn harmonizer(session: &Session) -> f64 {
        let block = &session.chain().roots()[0];
        block
            .parameters
            .value(parameters::find(block, HARMONIZER_TONIC).unwrap())
    }

    /// A note held long enough is the one played; the attack's and those that do not last pass.
    #[test]
    fn a_note_held_is_heard_and_a_passing_one_is_not() {
        let mut listening = TonicListening::new(0);
        assert_eq!(listening.read(50, Some(40)), Progress::Listening);
        assert_eq!(listening.read(100, Some(45)), Progress::Listening);
        assert_eq!(listening.read(350, Some(45)), Progress::Listening);
        assert_eq!(listening.read(400, Some(45)), Progress::Heard(45));
        let mut broken = TonicListening::new(0);
        broken.read(0, Some(45));
        broken.read(200, None);
        assert_eq!(broken.read(400, Some(45)), Progress::Listening);
        assert_eq!(broken.read(700, Some(45)), Progress::Heard(45));
    }

    #[test]
    fn without_a_note_held_it_gives_up() {
        let mut listening = TonicListening::new(1_000);
        assert_eq!(listening.read(5_000, None), Progress::Listening);
        assert_eq!(listening.read(10_900, Some(45)), Progress::Listening);
        assert_eq!(listening.read(11_000, None), Progress::GaveUp);
    }

    /// The note heard becomes the tonic, named in the language, in one step that undo takes back
    /// with the selection where it was.
    #[test]
    fn the_note_heard_becomes_the_tonic_in_one_undo_step() {
        let block = Node::block_of(Processor::Harmonizer, "H");
        let id = block.id;
        let mut session = Session::new(Chain::new(vec![block, Node::block("G")]).unwrap());
        session.select(Some(id));
        assert_eq!(harmonizer(&session), 4.0);
        let said = with_locale("fr", || set(&mut session, id, 45));
        assert_eq!(said.as_deref(), Some("Tonique : La."));
        assert_eq!(harmonizer(&session), 9.0);
        assert_eq!(session.selection(), Some(id));
        assert!(session.undo());
        assert_eq!(harmonizer(&session), 4.0);
        assert_eq!(session.selection(), Some(id));
        assert!(!session.undo(), "one step only");
        assert!(session.redo());
        assert_eq!(harmonizer(&session), 9.0);
    }

    #[test]
    fn a_block_gone_or_of_another_kind_keeps_its_settings() {
        let gain = Node::block("G");
        let gain_id = gain.id;
        let mut session = Session::new(Chain::new(vec![gain]).unwrap());
        let before = session.chain().clone();
        assert_eq!(set(&mut session, gain_id, 45), None);
        assert_eq!(set(&mut session, NodeId::new(), 45), None);
        assert_eq!(session.chain(), &before);
        assert!(!session.undo());
    }

    #[test]
    fn a_harmonizer_in_a_bypassed_lane_is_bypassed() {
        let block = Node::block_of(Processor::Harmonizer, "H");
        let id = block.id;
        let mut lane = Node::lane("L", vec![block]);
        lane.bypassed = true;
        let chain = Chain::new(vec![Node::section(
            "S",
            vec![lane, Node::lane("M", vec![])],
        )])
        .unwrap();
        assert!(bypassed(&chain, id));
        let alone = Node::block_of(Processor::Harmonizer, "H");
        let alone_id = alone.id;
        assert!(!bypassed(&Chain::new(vec![alone]).unwrap(), alone_id));
    }
}
