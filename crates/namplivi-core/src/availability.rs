//! Whether a command can act now, decided in one place: the menu bar greys what cannot, the
//! palette and the help say it is unavailable, and the command itself refuses with the same
//! reason when its shortcut or the menu still sends it.

use crate::announcements::Announcement;
use crate::audio::State;
use crate::chain::{NodeKind, Processor};
use crate::commands::CommandId;
use crate::features::Features;
use crate::harmonizer_tonic;
use crate::lane_levels;
use crate::meter::{Change, Sound};
use crate::output_level::{cut_text, not_clipping_text};
use crate::parameters;
use crate::project_files::Neighbours;
use crate::session::{MAX_LANES, Session, settings_reset};
use crate::tabs::{TabError, TabKind, Tabs, held_by_the_daw, remote_refusal_text};
use crate::text::{fill, t};
use crate::updates::UpdateState;

/// What a command's availability depends on, read once for every command it is asked about.
pub struct Situation<'a, F> {
    /// The tabs, the one in front holding the session the chain's commands act on.
    pub tabs: &'a Tabs<F>,
    /// A TONE3000 session is kept on this computer.
    pub signed_in: bool,
    /// The meter's window is open: Ctrl+L brings it forward, whatever the selection.
    pub meter_open: bool,
    /// What the engine of the tab in front plays and answers; `None` before the local engine is
    /// loaded, when nothing is denied.
    pub features: Option<Features>,
    /// Whether this run looks for updates, and whether a flow runs.
    pub update: UpdateState,
    /// The engine could not be loaded: its last load failed.
    pub engine_missing: bool,
    /// The projects before and after the one of the tab in front, in its folder; `None` when its
    /// chain comes from no file. Read only for the commands that go to them, as it reads the folder.
    pub neighbours: &'a dyn Fn() -> Option<Neighbours>,
    /// The sound of the tab in front.
    pub sound: Sound,
    /// Nothing of the output of the tab in front is heard: the emergency mute holds it, or the
    /// engine muted it after a fault. The engine then measures nothing of the output.
    pub output_cut: bool,
}

/// Why a command cannot act now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hindrance {
    /// The chain or its history does not allow the edit: the command does nothing, unsaid.
    Chain,
    /// No block is selected, for a command on the selected block.
    NoBlock,
    /// The selected block is not a NAM block.
    NotNam,
    /// The selected block plays no impulse response, for the command that chooses one.
    TakesNoImpulseResponse,
    /// The selected NAM block has no impulse response to take off.
    NoImpulseResponse,
    /// The selected block is not a delay, for a command on a delay.
    NotDelay,
    /// The selected delay has no loop model to take off.
    NoLoopModel,
    /// The selected block is not a harmonizer, for a command on a harmonizer.
    NotHarmonizer,
    /// The selected harmonizer is bypassed, by itself, its lane or its section: it recognizes no note.
    HarmonizerBypassed,
    /// The selected block's settings are already those a reset puts back: its preset's, `true`, or
    /// those it starts with.
    AlreadyReset {
        preset: bool,
    },
    /// Neither a lane nor a block of a lane is selected, for a command on a lane.
    NoLane,
    /// No section is selected nor holds the selection, for a command on a section.
    NoSection,
    /// The section is bypassed: none of its lanes plays.
    SectionBypassed,
    /// Fewer than two lanes of the section play: there is nothing to match.
    TooFewLanes,
    /// Pasting a copied lane where no lane is selected: it goes after one.
    NoLaneToPasteAfter,
    /// Pasting a copied section where a lane or a block of a lane is selected.
    SectionOffTheFirstLevel,
    /// One more lane in a section that holds [`MAX_LANES`].
    NoRoomForALane,
    /// Duplicating a section in parallel: its copy would be a section in a lane.
    SectionInParallel,
    /// Moving up what is already the first of its siblings.
    AtTheTop(NodeKind),
    /// Moving down what is already the last of its siblings.
    AtTheBottom(NodeKind),
    /// Moving a block of the first lane to the previous one.
    NoLaneOnTheLeft,
    /// Moving a block of the last lane to the next one.
    NoLaneOnTheRight,
    /// Moving to another lane a block that is in none.
    BlockInNoLane,
    /// Moving to another lane what is no block: a lane, or a section.
    NoBlockOfALane,
    /// The chain comes from no file: no project follows or precedes it.
    NoProjectFile,
    /// No project before the open one in its folder.
    FirstProject,
    /// No project after the open one in its folder.
    LastProject,
    /// The tab in front is an instance's: the DAW holds its sound.
    Remote,
    Tab(TabError),
    SignedOut,
    /// The loaded engine does not play the kind of block the command adds.
    Feature,
    /// The update command, in a run that looks for no update or while a flow runs.
    Update(UpdateState),
    /// The local engine is missing or has no tuner.
    NoTuner,
    /// Correcting the output's clipping, with nothing over its ceiling.
    NotClipping,
    /// A command that listens to the user playing, with the application's sound stopped.
    SoundStopped,
    /// The same while the device lost is awaited: the sound comes back with it, and starting or
    /// stopping it would end the wait.
    DeviceAwaited,
    /// The same in the tab of an instance its DAW does not play.
    HostStopped,
    /// Checking the output's level while nothing of the output is heard.
    OutputCut,
    /// Checking or correcting the output's level while a browser plays a file tried in place of what
    /// the chain holds.
    Previewing,
}

impl Hindrance {
    /// What the command says when it is sent anyway; `None` when it runs and speaks for itself,
    /// or does nothing unsaid.
    pub fn refusal(&self) -> Option<String> {
        match self {
            Hindrance::NoBlock => Some(t("Select a block of the chain.")),
            Hindrance::NotNam => Some(t("This block is not a NAM block.")),
            Hindrance::TakesNoImpulseResponse => {
                Some(t("This block does not take an impulse response."))
            }
            Hindrance::NoImpulseResponse => Some(t("This block has no impulse response.")),
            Hindrance::NotDelay => Some(t("This block is not a delay.")),
            Hindrance::NoLoopModel => Some(t("This delay has no loop model.")),
            Hindrance::NotHarmonizer => Some(t("This block is not a harmonizer.")),
            Hindrance::HarmonizerBypassed => Some(t(
                "This harmonizer is bypassed, or its lane or section is. It must be active to recognize your note.",
            )),
            Hindrance::AlreadyReset { preset: true } => {
                Some(t("The block's settings are already those of its preset."))
            }
            Hindrance::AlreadyReset { preset: false } => {
                Some(t("The block's settings are already those it starts with."))
            }
            Hindrance::NoLane => Some(t("Select a lane of a parallel section.")),
            Hindrance::NoSection => Some(t(
                "Select a parallel section, one of its lanes or a block of a lane.",
            )),
            Hindrance::SectionBypassed => Some(t("This parallel section is bypassed.")),
            Hindrance::TooFewLanes => Some(t(
                "Matching the levels takes at least two lanes that are active and not muted.",
            )),
            Hindrance::NoLaneToPasteAfter => Some(t(
                "To paste the copied lane, first select a lane. The copy goes after it.",
            )),
            Hindrance::SectionOffTheFirstLevel => Some(t(
                "A parallel section cannot go inside another one. Select the one you are in, and the copy goes after it.",
            )),
            Hindrance::NoRoomForALane => Some(fill(
                &t("A parallel section has {0} lanes at most."),
                &[&MAX_LANES.to_string()],
            )),
            Hindrance::SectionInParallel => Some(t(
                "A section cannot be duplicated in parallel. Copy it, then paste it.",
            )),
            Hindrance::AtTheTop(NodeKind::Block) => Some(t("Block at the top.")),
            Hindrance::AtTheTop(NodeKind::Section) => Some(t("Section at the top.")),
            Hindrance::AtTheTop(NodeKind::Lane) => Some(t("Lane at the top.")),
            Hindrance::AtTheBottom(NodeKind::Block) => Some(t("Block at the bottom.")),
            Hindrance::AtTheBottom(NodeKind::Section) => Some(t("Section at the bottom.")),
            Hindrance::AtTheBottom(NodeKind::Lane) => Some(t("Lane at the bottom.")),
            Hindrance::NoLaneOnTheLeft => Some(t("No lane on the left.")),
            Hindrance::NoLaneOnTheRight => Some(t("No lane on the right.")),
            Hindrance::BlockInNoLane => Some(t("This block is not in a lane.")),
            Hindrance::NoBlockOfALane => Some(t("Select a block of a lane.")),
            Hindrance::NoProjectFile => Some(t(
                "This chain is not in a file. Save it or open one to go to the next or previous chain.",
            )),
            Hindrance::FirstProject => Some(t("First chain of the folder.")),
            Hindrance::LastProject => Some(t("Last chain of the folder.")),
            Hindrance::Remote => Some(remote_refusal_text()),
            Hindrance::Tab(error) => Some(error.text()),
            Hindrance::SignedOut => Some(t("Not signed in to TONE3000.")),
            Hindrance::Update(UpdateState::Running) => {
                Some(t("An update check is already under way."))
            }
            Hindrance::Update(_) => Some(t("This copy of Namplivi does not look for updates.")),
            Hindrance::NoTuner => Some(t(
                "The tuner cannot open: the audio engine is missing or too old. Reinstall Namplivi.",
            )),
            Hindrance::NotClipping => Some(not_clipping_text()),
            Hindrance::SoundStopped => {
                Some(t("Audio is stopped. Start it with F5, then try again."))
            }
            Hindrance::DeviceAwaited => Some(t(
                "The audio device is not responding. Check that it is connected and wait for the sound to come back, then try again.",
            )),
            Hindrance::HostStopped => Some(t(
                "Your music software is not playing this track. Start playback there, then try again.",
            )),
            Hindrance::OutputCut => Some(cut_text()),
            Hindrance::Previewing => Some(t("A preview is playing. Stop it, then try again.")),
            Hindrance::Chain | Hindrance::Feature => None,
        }
    }

    /// Which announcement its refusal is, for the level it is said at; `None` when it says none.
    pub fn announcement(&self) -> Option<Announcement> {
        match self {
            Hindrance::NoBlock => Some(Announcement::NoBlock),
            Hindrance::NotNam => Some(Announcement::NotNam),
            Hindrance::NoImpulseResponse => Some(Announcement::NoImpulseResponse),
            Hindrance::TakesNoImpulseResponse
            | Hindrance::NotDelay
            | Hindrance::NotHarmonizer
            | Hindrance::HarmonizerBypassed => Some(Announcement::WrongBlock),
            Hindrance::NoLoopModel => Some(Announcement::NoLoopModel),
            Hindrance::NoLane
            | Hindrance::NoSection
            | Hindrance::SectionBypassed
            | Hindrance::TooFewLanes => Some(Announcement::NoLane),
            Hindrance::NoLaneToPasteAfter
            | Hindrance::SectionOffTheFirstLevel
            | Hindrance::NoRoomForALane
            | Hindrance::SectionInParallel
            | Hindrance::AtTheTop(_)
            | Hindrance::AtTheBottom(_)
            | Hindrance::NoLaneOnTheLeft
            | Hindrance::NoLaneOnTheRight
            | Hindrance::BlockInNoLane
            | Hindrance::NoBlockOfALane
            | Hindrance::AlreadyReset { .. } => Some(Announcement::EditRefused),
            Hindrance::NoProjectFile | Hindrance::FirstProject | Hindrance::LastProject => {
                Some(Announcement::NoNeighbourProject)
            }
            Hindrance::Remote => Some(Announcement::HeldByTheDaw),
            Hindrance::Tab(_) => Some(Announcement::TabRefused),
            Hindrance::SignedOut => Some(Announcement::NotSignedIn),
            Hindrance::Update(_) => Some(Announcement::UpdateRefused),
            Hindrance::NoTuner => Some(Announcement::NoTuner),
            Hindrance::NotClipping => Some(Announcement::OutputCorrected),
            Hindrance::SoundStopped
            | Hindrance::DeviceAwaited
            | Hindrance::HostStopped
            | Hindrance::OutputCut
            | Hindrance::Previewing => Some(Announcement::NoSound),
            Hindrance::Chain | Hindrance::Feature => None,
        }
    }
}

impl<F: Clone> Situation<'_, F> {
    /// Why `id` cannot act now; `None` when it can.
    pub fn hindrance(&self, id: CommandId) -> Option<Hindrance> {
        let tab = self.tabs.current();
        // Cut by the emergency mute, its sound is the application's to give back.
        if matches!(tab.kind(), TabKind::Remote(_)) && held_by_the_daw(id) && !self.output_cut {
            return Some(Hindrance::Remote);
        }
        if let Some(error) = self.tabs.refusal(id) {
            return Some(Hindrance::Tab(error));
        }
        let session = tab.session();
        let selected = session.selected().filter(|n| n.kind == NodeKind::Block);
        let previewing = session.preview().is_some().then_some(Hindrance::Previewing);
        let block = |acts: bool| match selected {
            None => Some(Hindrance::NoBlock),
            Some(_) if !acts => Some(Hindrance::NotNam),
            Some(_) => None,
        };
        match id {
            CommandId::SignOutTone3000 => (!self.signed_in).then_some(Hindrance::SignedOut),
            CommandId::CheckForUpdate => {
                (self.update != UpdateState::Idle).then_some(Hindrance::Update(self.update))
            }
            CommandId::NextProject => match (self.neighbours)() {
                None => Some(Hindrance::NoProjectFile),
                Some(found) => found.next.is_none().then_some(Hindrance::LastProject),
            },
            CommandId::PreviousProject => match (self.neighbours)() {
                None => Some(Hindrance::NoProjectFile),
                Some(found) => found.previous.is_none().then_some(Hindrance::FirstProject),
            },
            CommandId::OpenNamMeter if self.meter_open => None,
            // The instance's plugin is this application's own version: its engine runs the tuner.
            CommandId::Tuner if matches!(tab.kind(), TabKind::Remote(_)) => None,
            CommandId::Tuner => (self.engine_missing
                || self.features.is_some_and(|f| f.0 & Features::TUNER == 0))
            .then_some(Hindrance::NoTuner),
            CommandId::CheckInputLevel => self.no_sound(),
            CommandId::CheckOutputLevel => self
                .no_sound()
                .or(self.output_cut.then_some(Hindrance::OutputCut))
                .or(previewing),
            // What is held then is the file tried's.
            CommandId::CorrectOutput => {
                previewing.or(tab.overshoot().is_none().then_some(Hindrance::NotClipping))
            }
            CommandId::MatchLanes => match lane_levels::section(session) {
                None => Some(Hindrance::NoSection),
                Some(section) if section.bypassed => Some(Hindrance::SectionBypassed),
                Some(section) if lane_levels::matched(section).count() < 2 => {
                    Some(Hindrance::TooFewLanes)
                }
                Some(_) => self.no_sound(),
            },
            CommandId::TonicByEar => match selected {
                None => Some(Hindrance::NoBlock),
                Some(node) if !harmonizer_tonic::is_harmonizer(node) => {
                    Some(Hindrance::NotHarmonizer)
                }
                Some(node) if harmonizer_tonic::bypassed(session.chain(), node.id) => {
                    Some(Hindrance::HarmonizerBypassed)
                }
                Some(_) => self
                    .no_sound()
                    .or(self.output_cut.then_some(Hindrance::OutputCut))
                    .or(previewing),
            },
            CommandId::LoadModel => block(selected.is_some_and(|n| n.processor.takes_model())),
            CommandId::ImpulseResponse => match selected {
                None => Some(Hindrance::NoBlock),
                Some(node) => (!node.processor.takes_impulse_response())
                    .then_some(Hindrance::TakesNoImpulseResponse),
            },
            CommandId::RemoveImpulseResponse => {
                // A convolution block never loses its own response: only Ctrl+R replaces it.
                let nam = selected.is_some_and(|n| n.processor == Processor::Nam);
                let has_one = selected.is_some_and(|n| n.impulse_response.is_some());
                block(nam).or((!has_one).then_some(Hindrance::NoImpulseResponse))
            }
            CommandId::OpenNamMeter => {
                block(selected.is_some_and(|n| n.processor == Processor::Nam))
            }
            CommandId::RemoveLoopModel => {
                let delay = selected.filter(|n| n.processor == Processor::Delay);
                match (selected, delay) {
                    (None, _) => Some(Hindrance::NoBlock),
                    (Some(_), None) => Some(Hindrance::NotDelay),
                    (_, Some(d)) if id == CommandId::RemoveLoopModel && d.model.is_none() => {
                        Some(Hindrance::NoLoopModel)
                    }
                    _ => None,
                }
            }
            CommandId::ResetSettings => match selected {
                None => Some(Hindrance::NoBlock),
                Some(node) if settings_reset(node, parameters::Song::Reset).is_none() => {
                    Some(Hindrance::AlreadyReset {
                        preset: parameters::on_a_preset(node),
                    })
                }
                Some(_) => None,
            },
            // The browser opens any folder: whether there is a preset to load is not known here.
            CommandId::SaveBlockPreset | CommandId::LoadBlockPreset => block(true),
            CommandId::PanLeft | CommandId::PanRight | CommandId::CentrePan => {
                session.panned_lane().is_none().then_some(Hindrance::NoLane)
            }
            _ if !session.available(id) => Some(refused_edit(session, id)),
            _ if self.features.is_some_and(|f| !f.permits(id)) => Some(Hindrance::Feature),
            _ => None,
        }
    }

    /// Why a listening would hear nothing in the tab in front; `None` when its sound plays, starts,
    /// or cannot be told yet.
    pub fn no_sound(&self) -> Option<Hindrance> {
        (self.sound.retires() == Some(Change::Audio)).then_some(match self.sound {
            Sound::Local(State::Waiting) => Hindrance::DeviceAwaited,
            Sound::Local(_) => Hindrance::SoundStopped,
            Sound::Instance(_) => Hindrance::HostStopped,
        })
    }

    pub fn available(&self, id: CommandId) -> bool {
        self.hindrance(id).is_none()
    }
}

/// Why `session` does not allow the edit `id`.
fn refused_edit(session: &Session, id: CommandId) -> Hindrance {
    let selected = session.selected().map(|n| n.kind);
    let copied = session.clipboard().map(|n| n.kind);
    match (id, selected) {
        (CommandId::MoveUp, Some(kind)) => Hindrance::AtTheTop(kind),
        (CommandId::MoveDown, Some(kind)) => Hindrance::AtTheBottom(kind),
        (CommandId::MoveLeft, Some(_)) if session.place_in_a_lane().is_some() => {
            Hindrance::NoLaneOnTheLeft
        }
        (CommandId::MoveRight, Some(_)) if session.place_in_a_lane().is_some() => {
            Hindrance::NoLaneOnTheRight
        }
        (CommandId::MoveLeft | CommandId::MoveRight, Some(NodeKind::Block)) => {
            Hindrance::BlockInNoLane
        }
        (CommandId::MoveLeft | CommandId::MoveRight, Some(_)) => Hindrance::NoBlockOfALane,
        (CommandId::Duplicate, Some(NodeKind::Section)) => Hindrance::SectionInParallel,
        (CommandId::Duplicate | CommandId::AddParallel, Some(_)) => Hindrance::NoRoomForALane,
        (CommandId::Paste, Some(NodeKind::Lane)) if copied == Some(NodeKind::Lane) => {
            Hindrance::NoRoomForALane
        }
        (CommandId::Paste, _) if copied == Some(NodeKind::Lane) => Hindrance::NoLaneToPasteAfter,
        (CommandId::Paste, _) if copied == Some(NodeKind::Section) => {
            Hindrance::SectionOffTheFirstLevel
        }
        _ => Hindrance::Chain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcements::Verbosity;
    use crate::chain::{Chain, Node, NodeId};
    use crate::commands::Registry;
    use crate::impulse::ImpulseResponseAsset;
    use crate::model::ModelAsset;
    use crate::platform::Platform;
    use crate::tabs::InstanceId;
    use crate::text::{command_label, plain, with_locale};

    /// A session on a NAM block "amp" and a gain block "level", the NAM block selected.
    fn blocks() -> (Session, NodeId, NodeId) {
        let amp = Node::block("amp");
        let level = Node::block_of(Processor::Gain, "level");
        let (amp_id, level_id) = (amp.id, level.id);
        let session = Session::new(Chain::new(vec![amp, level]).unwrap());
        (session, amp_id, level_id)
    }

    fn local(session: Session) -> Tabs<()> {
        Tabs::new("Song", session)
    }

    fn hindrance(tabs: &Tabs<()>, id: CommandId) -> Option<Hindrance> {
        Situation {
            tabs,
            signed_in: false,
            meter_open: false,
            update: UpdateState::Idle,
            features: None,
            engine_missing: false,
            neighbours: &|| None,
            sound: Sound::Local(State::Stopped),
            output_cut: false,
        }
        .hindrance(id)
    }

    #[test]
    fn the_selected_block_commands_need_a_block_of_their_kind() {
        let (mut session, amp, level) = blocks();
        let tabs = local(session.clone());
        for id in [
            CommandId::LoadModel,
            CommandId::ImpulseResponse,
            CommandId::OpenNamMeter,
        ] {
            assert_eq!(hindrance(&tabs, id), None, "{id:?} on a NAM block");
        }

        session.select(Some(level));
        let tabs = local(session.clone());
        assert_eq!(hindrance(&tabs, CommandId::LoadModel), None);
        assert_eq!(
            hindrance(&tabs, CommandId::ImpulseResponse),
            Some(Hindrance::TakesNoImpulseResponse)
        );
        assert_eq!(
            hindrance(&tabs, CommandId::OpenNamMeter),
            Some(Hindrance::NotNam)
        );

        session.select(None);
        let tabs = local(session.clone());
        for id in [
            CommandId::LoadModel,
            CommandId::ImpulseResponse,
            CommandId::OpenNamMeter,
        ] {
            assert_eq!(hindrance(&tabs, id), Some(Hindrance::NoBlock), "{id:?}");
        }

        session.select(Some(amp));
        let response = ImpulseResponseAsset {
            path: "cab.wav".to_string(),
            sha256: "0".repeat(64),
            sample_rate: 48_000,
            channels: 1,
            frames: 4800,
            cabinet: true,
        };
        assert!(session.set_impulse_response(amp, Some(response)));
        let tabs = local(session);
        assert_eq!(hindrance(&tabs, CommandId::ImpulseResponse), None);
    }

    /// The block commands on an effect block, on a section or a lane, and on a gain block that a
    /// model turns into a NAM block.
    #[test]
    fn effects_sections_and_lanes_refuse_the_block_commands() {
        let block_commands = [
            CommandId::LoadModel,
            CommandId::ImpulseResponse,
            CommandId::OpenNamMeter,
        ];
        let mut session = Session::new(Chain::empty());
        for effect in [
            Processor::Delay,
            Processor::Reverb,
            Processor::Compressor,
            Processor::NoiseGate,
        ] {
            session.add_block(effect, "fx").unwrap();
            let tabs = local(session.clone());
            for id in block_commands {
                // A delay takes a loop model.
                let expected = match id {
                    CommandId::LoadModel if effect == Processor::Delay => None,
                    CommandId::ImpulseResponse => Some(Hindrance::TakesNoImpulseResponse),
                    _ => Some(Hindrance::NotNam),
                };
                assert_eq!(hindrance(&tabs, id), expected, "{id:?} {effect:?}");
            }
        }

        let lane = Node::lane("A", vec![]);
        let section = Node::section("par", vec![lane.clone()]);
        let mut session = Session::new(Chain::new(vec![section.clone()]).unwrap());
        for selected in [section.id, lane.id] {
            session.select(Some(selected));
            let tabs = local(session.clone());
            for id in block_commands {
                assert_eq!(hindrance(&tabs, id), Some(Hindrance::NoBlock), "{id:?}");
            }
        }

        let mut session = Session::new(Chain::empty());
        let gain = session.add_block(Processor::Gain, "Gain").unwrap();
        let model = ModelAsset {
            path: "plexi.nam".to_string(),
            sha256: "0".repeat(64),
            assumed_sample_rate: None,
            submodel: None,
        };
        assert!(session.set_model(gain, model, None));
        let tabs = local(session);
        assert_eq!(hindrance(&tabs, CommandId::ImpulseResponse), None);
        assert_eq!(hindrance(&tabs, CommandId::OpenNamMeter), None);
    }

    /// A convolution block keeps its response: Ctrl+R chooses the file that replaces it, and
    /// removing it is refused, with its reason.
    #[test]
    fn on_a_convolution_block_ctrl_r_replaces_the_response_and_never_removes_it() {
        let response = ImpulseResponseAsset {
            path: "room.wav".to_string(),
            sha256: "0".repeat(64),
            sample_rate: 48_000,
            channels: 2,
            frames: 4800,
            cabinet: true,
        };
        let mut session = Session::new(Chain::empty());
        let room = session.add_convolution("room", response).unwrap();
        assert_eq!(session.selection(), Some(room));
        let tabs = local(session.clone());
        assert_eq!(hindrance(&tabs, CommandId::ImpulseResponse), None);
        for id in [
            CommandId::RemoveImpulseResponse,
            CommandId::LoadModel,
            CommandId::OpenNamMeter,
        ] {
            assert_eq!(hindrance(&tabs, id), Some(Hindrance::NotNam), "{id:?}");
        }
        // Taking it off is refused by the session too.
        assert!(!session.set_impulse_response(room, None));
    }

    /// Ctrl+Shift+I acts only on a NAM block that has an impulse response, and says why not
    /// anywhere else: on a NAM block without one, on another block, with nothing selected.
    #[test]
    fn removing_the_impulse_response_needs_a_nam_block_that_has_one() {
        let remove = CommandId::RemoveImpulseResponse;
        let (mut session, amp, level) = blocks();
        assert_eq!(
            hindrance(&local(session.clone()), remove),
            Some(Hindrance::NoImpulseResponse),
            "a NAM block without one"
        );
        let response = ImpulseResponseAsset {
            path: "cab.wav".to_string(),
            sha256: "0".repeat(64),
            sample_rate: 48_000,
            channels: 1,
            frames: 4800,
            cabinet: true,
        };
        assert!(session.set_impulse_response(amp, Some(response)));
        let tabs = local(session.clone());
        assert_eq!(hindrance(&tabs, remove), None, "a NAM block with one");
        assert_eq!(
            hindrance(&tabs, CommandId::ImpulseResponse),
            None,
            "Ctrl+R still chooses one"
        );
        session.select(Some(level));
        assert_eq!(
            hindrance(&local(session.clone()), remove),
            Some(Hindrance::NotNam),
            "a gain block"
        );
        session.select(None);
        assert_eq!(
            hindrance(&local(session.clone()), remove),
            Some(Hindrance::NoBlock),
            "no block"
        );
        assert!(session.undo());
        session.select(Some(amp));
        assert_eq!(
            hindrance(&local(session), remove),
            Some(Hindrance::NoImpulseResponse),
            "its response taken back by undo"
        );
        with_locale("fr", || {
            assert_eq!(
                Hindrance::NoImpulseResponse.refusal().as_deref(),
                Some("Ce bloc n’a pas de réponse impulsionnelle.")
            );
            assert_eq!(
                Hindrance::NotNam.refusal().as_deref(),
                Some("Ce bloc n’est pas un bloc NAM.")
            );
            assert_eq!(
                Hindrance::NoBlock.refusal().as_deref(),
                Some("Sélectionnez un bloc de la chaîne.")
            );
        });
        assert_eq!(
            Hindrance::NoImpulseResponse.announcement(),
            Some(Announcement::NoImpulseResponse)
        );
    }

    /// Ctrl+R has one label, in the menu and the palette, whatever the selection.
    #[test]
    fn ctrl_r_is_labelled_choose_an_impulse_response() {
        with_locale("fr", || {
            assert_eq!(
                plain(&command_label(CommandId::ImpulseResponse)),
                "Choisir une réponse impulsionnelle…"
            );
            assert_eq!(
                plain(&command_label(CommandId::RemoveImpulseResponse)),
                "Retirer la réponse impulsionnelle"
            );
        });
    }

    /// The pan commands act on a lane or a block of a lane, and say why not anywhere else.
    #[test]
    fn the_pan_commands_need_a_lane_or_a_block_of_a_lane() {
        let pans = [
            CommandId::PanLeft,
            CommandId::PanRight,
            CommandId::CentrePan,
        ];
        let lane = Node::lane("A", vec![Node::block("drive")]);
        let drive = lane.children[0].id;
        let section = Node::section("par", vec![lane.clone(), Node::lane("B", vec![])]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        for selected in [Some(amp.id), Some(section.id), None] {
            session.select(selected);
            let tabs = local(session.clone());
            for id in pans {
                assert_eq!(hindrance(&tabs, id), Some(Hindrance::NoLane), "{id:?}");
            }
        }
        for selected in [lane.id, drive] {
            session.select(Some(selected));
            let tabs = local(session.clone());
            for id in pans {
                assert_eq!(hindrance(&tabs, id), None, "{id:?}");
            }
        }
        with_locale("fr", || {
            assert_eq!(
                Hindrance::NoLane.refusal().as_deref(),
                Some("Sélectionnez une voie d’une section parallèle.")
            );
        });
        assert_eq!(Hindrance::NoLane.announcement(), Some(Announcement::NoLane));
    }

    #[test]
    fn the_meter_already_open_comes_forward_whatever_the_selection() {
        let tabs = local(Session::new(Chain::empty()));
        let situation = Situation {
            tabs: &tabs,
            signed_in: false,
            meter_open: true,
            update: UpdateState::Idle,
            features: None,
            engine_missing: false,
            neighbours: &|| None,
            sound: Sound::Local(State::Stopped),
            output_cut: false,
        };
        assert!(situation.available(CommandId::OpenNamMeter));
    }

    #[test]
    fn f5_is_refused_in_an_instances_tab_only_and_the_audio_configuration_in_none() {
        let mut tabs = local(Session::new(Chain::empty()));
        let audio = [CommandId::AudioSettings, CommandId::AudioToggle];
        assert_eq!(audio.map(|id| hindrance(&tabs, id)), [None, None]);
        let index = tabs.open_remote(
            InstanceId("a".to_string()),
            "Lead",
            Session::new(Chain::empty()),
        );
        tabs.show(index, None);
        assert_eq!(
            audio.map(|id| hindrance(&tabs, id)),
            [None, Some(Hindrance::Remote)]
        );
        assert_eq!(hindrance(&tabs, CommandId::EmergencyMute), None);
    }

    #[test]
    fn f5_can_act_in_an_instances_tab_while_the_emergency_mute_holds_it() {
        let mut tabs = local(Session::new(Chain::empty()));
        let index = tabs.open_remote(
            InstanceId("a".to_string()),
            "Lead",
            Session::new(Chain::empty()),
        );
        tabs.show(index, None);
        let f5 = |output_cut| {
            Situation {
                tabs: &tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound: Sound::Instance(None),
                output_cut,
            }
            .hindrance(CommandId::AudioToggle)
        };
        assert_eq!(f5(true), None);
        assert_eq!(f5(false), Some(Hindrance::Remote));
    }

    #[test]
    fn closing_needs_another_tab_than_the_local_one_and_going_to_a_tab_needs_it_open() {
        let mut tabs = local(Session::new(Chain::empty()));
        assert_eq!(
            hindrance(&tabs, CommandId::CloseTab),
            Some(Hindrance::Tab(TabError::LocalTab))
        );
        assert_eq!(hindrance(&tabs, CommandId::GoToTab(1)), None);
        assert_eq!(
            hindrance(&tabs, CommandId::GoToTab(2)),
            Some(Hindrance::Tab(TabError::NoSuchTab(2)))
        );
        let index = tabs.open_remote(
            InstanceId("a".to_string()),
            "Lead",
            Session::new(Chain::empty()),
        );
        assert_eq!(hindrance(&tabs, CommandId::GoToTab(2)), None);
        assert_eq!(
            hindrance(&tabs, CommandId::GoToTab(3)),
            Some(Hindrance::Tab(TabError::NoSuchTab(3)))
        );
        tabs.show(index, None);
        assert_eq!(hindrance(&tabs, CommandId::CloseTab), None);
    }

    #[test]
    fn signing_out_needs_a_session_kept() {
        let tabs = local(Session::new(Chain::empty()));
        let with = |signed_in| Situation {
            tabs: &tabs,
            signed_in,
            meter_open: false,
            update: UpdateState::Idle,
            features: None,
            engine_missing: false,
            neighbours: &|| None,
            sound: Sound::Local(State::Stopped),
            output_cut: false,
        };
        assert_eq!(
            with(false).hindrance(CommandId::SignOutTone3000),
            Some(Hindrance::SignedOut)
        );
        assert!(with(true).available(CommandId::SignOutTone3000));
    }

    #[test]
    fn an_engine_without_an_effect_denies_adding_it() {
        let tabs = local(Session::new(Chain::empty()));
        let situation = Situation {
            tabs: &tabs,
            signed_in: false,
            meter_open: false,
            update: UpdateState::Idle,
            features: Some(Features(Features::DELAY)),
            engine_missing: false,
            neighbours: &|| None,
            sound: Sound::Local(State::Stopped),
            output_cut: false,
        };
        assert!(situation.available(CommandId::AddDelay));
        assert_eq!(
            situation.hindrance(CommandId::AddReverb),
            Some(Hindrance::Feature)
        );
    }

    #[test]
    fn the_tuner_needs_a_local_engine_that_runs_one_and_says_why_otherwise() {
        let mut tabs = local(Session::new(Chain::empty()));
        fn situation(
            tabs: &Tabs<()>,
            features: Option<Features>,
            engine_missing: bool,
        ) -> Situation<'_, ()> {
            Situation {
                tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features,
                engine_missing,
                neighbours: &|| None,
                sound: Sound::Local(State::Stopped),
                output_cut: false,
            }
        }
        let tuner = |s: Situation<'_, ()>| s.hindrance(CommandId::Tuner);
        // Not loaded yet: opening the tuner loads it.
        assert_eq!(tuner(situation(&tabs, None, false)), None);
        assert_eq!(
            tuner(situation(&tabs, Some(Features(Features::TUNER)), false)),
            None
        );
        assert_eq!(
            tuner(situation(&tabs, Some(Features(Features::DELAY)), false)),
            Some(Hindrance::NoTuner)
        );
        assert_eq!(
            tuner(situation(&tabs, None, true)),
            Some(Hindrance::NoTuner)
        );
        let index = tabs.open_remote(
            InstanceId("a".to_string()),
            "Lead",
            Session::new(Chain::empty()),
        );
        tabs.show(index, None);
        // A remote tab: the instance runs the tuner; the local engine has nothing to do with it.
        assert_eq!(
            tuner(situation(&tabs, Some(Features(Features::TUNER)), true)),
            None
        );
        with_locale("en", || {
            assert_eq!(
                Hindrance::NoTuner.refusal().as_deref(),
                Some(
                    "The tuner cannot open: the audio engine is missing or too old. Reinstall Namplivi."
                )
            );
        });
        assert_eq!(
            Hindrance::NoTuner.announcement(),
            Some(Announcement::NoTuner)
        );
        // The bit of api.h, its own: 8192 is Core Audio's.
        assert_eq!(Features::TUNER, 16384);
    }

    #[test]
    fn a_block_a_lane_or_a_section_already_at_the_end_says_so() {
        let drive = Node::block("drive");
        let a = Node::lane("A", vec![drive.clone()]);
        let b = Node::lane("B", vec![]);
        let section = Node::section("par", vec![a.clone(), b.clone()]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        for (selected, up, down) in [
            (amp.id, Some("Bloc tout en haut."), None),
            (section.id, None, Some("Section tout en bas.")),
            (a.id, Some("Voie tout en haut."), None),
            (b.id, None, Some("Voie tout en bas.")),
            (
                drive.id,
                Some("Bloc tout en haut."),
                Some("Bloc tout en bas."),
            ),
        ] {
            session.select(Some(selected));
            let tabs = local(session.clone());
            for (id, expected) in [(CommandId::MoveUp, up), (CommandId::MoveDown, down)] {
                let said = with_locale("fr", || hindrance(&tabs, id).map(|h| h.refusal()));
                assert_eq!(said, expected.map(|text| Some(text.to_string())), "{id:?}");
            }
        }
        // Nothing selected: nothing to move, nothing said.
        session.select(None);
        assert_eq!(
            hindrance(&local(session), CommandId::MoveUp),
            Some(Hindrance::Chain)
        );
    }

    #[test]
    fn a_move_to_another_lane_that_cannot_be_says_why() {
        let drive = Node::block("drive");
        let fuzz = Node::block("fuzz");
        let a = Node::lane("A", vec![drive.clone()]);
        let b = Node::lane("B", vec![fuzz.clone()]);
        let section = Node::section("par", vec![a.clone(), b.clone()]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        let outside = Some("Ce bloc n’est pas dans une voie.");
        let no_block = Some("Sélectionnez un bloc d’une voie.");
        for (selected, left, right) in [
            (drive.id, Some("Pas de voie à gauche."), None),
            (fuzz.id, None, Some("Pas de voie à droite.")),
            (amp.id, outside, outside),
            (section.id, no_block, no_block),
            (a.id, no_block, no_block),
        ] {
            session.select(Some(selected));
            let tabs = local(session.clone());
            for (id, expected) in [(CommandId::MoveLeft, left), (CommandId::MoveRight, right)] {
                let said = with_locale("fr", || hindrance(&tabs, id).map(|h| h.refusal()));
                assert_eq!(said, expected.map(|text| Some(text.to_string())), "{id:?}");
            }
        }
    }

    /// The menu, the palette and Ctrl+D all read this: a section only is refused, with its reason.
    #[test]
    fn duplicating_in_parallel_refuses_a_section_and_says_why() {
        let lane = Node::lane("A", vec![Node::block("drive")]);
        let drive = lane.children[0].id;
        let section = Node::section("par", vec![lane.clone(), Node::lane("B", vec![])]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        for (selected, expected) in [
            (amp.id, None),
            (drive, None),
            (lane.id, None),
            (section.id, Some(Hindrance::SectionInParallel)),
        ] {
            session.select(Some(selected));
            assert_eq!(
                hindrance(&local(session.clone()), CommandId::Duplicate),
                expected
            );
        }
        with_locale("fr", || {
            assert_eq!(
                Hindrance::SectionInParallel.refusal().as_deref(),
                Some("Une section ne se duplique pas en parallèle. Copiez-la, puis collez-la.")
            );
        });
    }

    #[test]
    fn a_copied_lane_is_refused_with_the_reason_outside_a_lane_and_past_the_eighth() {
        let lane = Node::lane("A", vec![Node::block("drive")]);
        let drive = lane.children[0].id;
        let section = Node::section("par", vec![lane.clone(), Node::lane("B", vec![])]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        session.select(Some(lane.id));
        assert!(session.copy());
        let asked = |session: &Session, id| hindrance(&local(session.clone()), id);
        for elsewhere in [Some(amp.id), Some(section.id), Some(drive), None] {
            session.select(elsewhere);
            assert_eq!(
                asked(&session, CommandId::Paste),
                Some(Hindrance::NoLaneToPasteAfter)
            );
        }
        session.select(Some(lane.id));
        assert_eq!(asked(&session, CommandId::Paste), None);
        for _ in 2..8 {
            assert_eq!(asked(&session, CommandId::Duplicate), None);
            assert!(session.duplicate("Parallel", "Lane"));
        }
        for id in [
            CommandId::Duplicate,
            CommandId::Paste,
            CommandId::AddParallel,
        ] {
            assert_eq!(
                asked(&session, id),
                Some(Hindrance::NoRoomForALane),
                "{id:?}"
            );
        }
        // A lane gone makes room again.
        assert!(session.delete());
        assert_eq!(asked(&session, CommandId::Duplicate), None);
        with_locale("fr", || {
            assert_eq!(
                Hindrance::NoLaneToPasteAfter.refusal().as_deref(),
                Some(
                    "Pour coller la voie copiée, sélectionnez d’abord une voie. La copie se place après elle."
                )
            );
            assert_eq!(
                Hindrance::NoRoomForALane.refusal().as_deref(),
                Some("Une section parallèle a 8 voies au plus.")
            );
        });
    }

    #[test]
    fn a_copied_section_is_refused_with_the_reason_in_a_section() {
        let lane = Node::lane("A", vec![Node::block("drive")]);
        let drive = lane.children[0].id;
        let section = Node::section("par", vec![lane.clone(), Node::lane("B", vec![])]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), section.clone()]).unwrap());
        session.select(Some(section.id));
        assert!(session.copy());
        let mut paste = |selected| {
            session.select(selected);
            hindrance(&local(session.clone()), CommandId::Paste)
        };
        for inside in [lane.id, drive] {
            assert_eq!(
                paste(Some(inside)),
                Some(Hindrance::SectionOffTheFirstLevel)
            );
        }
        for first_level in [Some(amp.id), Some(section.id), None] {
            assert_eq!(paste(first_level), None);
        }
        with_locale("fr", || {
            assert_eq!(
                Hindrance::SectionOffTheFirstLevel.refusal().as_deref(),
                Some(
                    "Une section parallèle ne peut pas aller dans une autre. Sélectionnez celle où vous êtes, et la copie se placera après elle."
                )
            );
        });
    }

    #[test]
    fn the_next_and_previous_projects_refuse_at_the_ends_and_for_a_chain_from_no_file() {
        let tabs = local(Session::new(Chain::empty()));
        let refusals = |found: Option<Neighbours>| {
            let situation = Situation {
                tabs: &tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| found.clone(),
                sound: Sound::Local(State::Stopped),
                output_cut: false,
            };
            [CommandId::PreviousProject, CommandId::NextProject].map(|id| situation.hindrance(id))
        };
        let path = || Some(std::path::PathBuf::from("Song.namplivi"));
        assert_eq!(
            refusals(None),
            [
                Some(Hindrance::NoProjectFile),
                Some(Hindrance::NoProjectFile)
            ]
        );
        assert_eq!(
            refusals(Some(Neighbours::default())),
            [Some(Hindrance::FirstProject), Some(Hindrance::LastProject)]
        );
        let (previous, next) = (path(), path());
        assert_eq!(refusals(Some(Neighbours { previous, next })), [None, None]);
        with_locale("fr", || {
            for (hindrance, said) in [
                (
                    Hindrance::NoProjectFile,
                    "Cette chaîne n’est pas dans un fichier. Enregistrez-la ou ouvrez-en une pour passer à la chaîne suivante ou précédente.",
                ),
                (Hindrance::FirstProject, "Première chaîne du dossier."),
                (Hindrance::LastProject, "Dernière chaîne du dossier."),
            ] {
                assert_eq!(hindrance.refusal().as_deref(), Some(said));
            }
        });
    }

    #[test]
    fn the_input_level_check_needs_the_sound_of_its_tab_and_says_how_to_have_it() {
        let tabs = local(Session::new(Chain::empty()));
        let refusal = |sound: Sound| {
            let situation = Situation {
                tabs: &tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound,
                output_cut: false,
            };
            situation.hindrance(CommandId::CheckInputLevel)
        };
        for (state, hindrance) in [
            (State::Stopped, Hindrance::SoundStopped),
            (State::Stopping, Hindrance::SoundStopped),
            (State::Waiting, Hindrance::DeviceAwaited),
        ] {
            let refused = refusal(Sound::Local(state));
            assert_eq!(refused, Some(hindrance), "{state:?}");
        }
        // The emergency mute cuts the output: the input is still heard.
        for state in [State::Starting, State::Running, State::Muted] {
            assert_eq!(refusal(Sound::Local(state)), None, "{state:?}");
        }
        assert_eq!(
            refusal(Sound::Instance(Some(false))),
            Some(Hindrance::HostStopped)
        );
        for playing in [Some(true), None] {
            assert_eq!(refusal(Sound::Instance(playing)), None, "{playing:?}");
        }
        with_locale("fr", || {
            assert_eq!(
                [
                    Hindrance::SoundStopped,
                    Hindrance::DeviceAwaited,
                    Hindrance::HostStopped
                ]
                .map(|h| h.refusal().unwrap()),
                [
                    "L’audio est arrêté. Démarrez-le avec F5, puis recommencez.",
                    "Le périphérique audio ne répond plus. Vérifiez qu’il est branché et attendez que le son revienne, puis recommencez.",
                    "Votre logiciel de musique ne joue pas cette piste. Lancez-y la lecture, puis recommencez.",
                ]
            );
        });
    }

    /// The menu, the palette and the key all read this: under the emergency mute the output level
    /// check refuses before listening, and the input level check still listens.
    #[test]
    fn the_output_level_check_refuses_while_the_output_is_cut_and_says_so() {
        let tabs = local(Session::new(Chain::empty()));
        let refusal = |sound: Sound, output_cut: bool, id: CommandId| {
            Situation {
                tabs: &tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound,
                output_cut,
            }
            .hindrance(id)
        };
        let check = CommandId::CheckOutputLevel;
        for sound in [Sound::Local(State::Muted), Sound::Instance(Some(true))] {
            assert_eq!(
                refusal(sound, true, check),
                Some(Hindrance::OutputCut),
                "{sound:?}"
            );
            assert_eq!(
                refusal(sound, true, CommandId::CheckInputLevel),
                None,
                "{sound:?}"
            );
        }
        assert_eq!(refusal(Sound::Local(State::Running), false, check), None);
        // Stopped, starting the sound is what is asked first.
        assert_eq!(
            refusal(Sound::Local(State::Stopped), true, check),
            Some(Hindrance::SoundStopped)
        );
        with_locale("fr", || {
            assert_eq!(
                Hindrance::OutputCut.refusal().as_deref(),
                Some("La sortie est coupée.")
            );
        });
        assert_eq!(
            Hindrance::OutputCut.announcement(),
            Some(Announcement::NoSound)
        );
    }

    /// While a file is tried, the output plays it and not the chain: the check of the output's level
    /// and its correction refuse at once, in every tab, and the general volume's keys still act.
    #[test]
    fn the_output_level_check_and_its_correction_refuse_during_a_preview_and_say_so() {
        use crate::levels::Levels;
        use crate::preview::{Preview, Trial};
        let boost = Node::block_of(Processor::Gain, "boost");
        let tried = boost.id;
        let mut tabs = local(Session::new(Chain::new(vec![boost]).unwrap()));
        let clips = |seconds: f64| Levels {
            output_peak: 2.0,
            played_seconds: seconds,
            ..Levels::default()
        };
        let play = |tabs: &mut Tabs<()>| {
            for quarter in 0..4 {
                tabs.current_mut()
                    .read_output(&clips(f64::from(quarter) / 4.0), true, false);
            }
        };
        let preview = |tabs: &mut Tabs<()>, on: bool| {
            let trial = Trial::Silent {
                reason: String::new(),
            };
            let tab = tabs.current_mut();
            tab.session_mut()
                .set_preview(on.then(|| Preview::new(tried, false, trial)));
            tab.follow_output();
        };
        let situation = |tabs: &Tabs<()>, sound: Sound, id: CommandId| {
            Situation {
                tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound,
                output_cut: false,
            }
            .hindrance(id)
        };
        play(&mut tabs);
        let running = Sound::Local(State::Running);
        assert_eq!(situation(&tabs, running, CommandId::CorrectOutput), None);
        preview(&mut tabs, true);
        play(&mut tabs);
        for sound in [running, Sound::Instance(Some(true))] {
            for id in [CommandId::CheckOutputLevel, CommandId::CorrectOutput] {
                assert_eq!(
                    situation(&tabs, sound, id),
                    Some(Hindrance::Previewing),
                    "{sound:?} {id:?}"
                );
            }
            for id in [CommandId::LowerVolume, CommandId::RaiseVolume] {
                assert_eq!(situation(&tabs, sound, id), None, "{sound:?} {id:?}");
            }
        }
        // Stopped, starting the sound is what is asked first.
        assert_eq!(
            situation(
                &tabs,
                Sound::Local(State::Stopped),
                CommandId::CheckOutputLevel
            ),
            Some(Hindrance::SoundStopped)
        );
        // What the file tried gave leaves the chain nothing to correct once it plays again.
        preview(&mut tabs, false);
        assert_eq!(
            situation(&tabs, running, CommandId::CorrectOutput),
            Some(Hindrance::NotClipping)
        );
        assert_eq!(situation(&tabs, running, CommandId::CheckOutputLevel), None);
        with_locale("fr", || {
            assert_eq!(
                Hindrance::Previewing.refusal().as_deref(),
                Some("Une préécoute est en cours. Arrêtez-la, puis recommencez.")
            );
        });
        assert_eq!(
            Hindrance::Previewing.announcement(),
            Some(Announcement::NoSound)
        );
    }

    #[test]
    fn the_output_is_corrected_only_when_it_clips_whatever_its_sound_does_since() {
        use crate::levels::Levels;
        let mut tabs = local(Session::new(Chain::empty()));
        let refused = Some(Hindrance::NotClipping);
        assert_eq!(hindrance(&tabs, CommandId::CorrectOutput), refused);
        // The first readings may still tell of before the chain.
        for (quarter, peak) in [(0, 2.0), (1, 2.0), (2, 0.9)] {
            let levels = Levels {
                output_peak: peak,
                played_seconds: f64::from(quarter) / 4.0,
                ..Levels::default()
            };
            tabs.current_mut().read_output(&levels, true, false);
            assert_eq!(hindrance(&tabs, CommandId::CorrectOutput), refused);
        }
        let clips = Levels {
            output_peak: 2.0,
            played_seconds: 1.0,
            ..Levels::default()
        };
        tabs.current_mut().read_output(&clips, true, false);
        // The sound is stopped here.
        assert_eq!(hindrance(&tabs, CommandId::CorrectOutput), None);
        tabs.current_mut().output_corrected();
        assert_eq!(hindrance(&tabs, CommandId::CorrectOutput), refused);
        with_locale("fr", || {
            let said = Hindrance::NotClipping.refusal();
            assert_eq!(said.as_deref(), Some("La sortie ne sature pas."));
        });
    }

    #[test]
    fn matching_the_lanes_needs_a_section_two_lanes_that_play_and_the_sound() {
        let mute = |lane: &mut Node| {
            let mute = crate::parameters::find(lane, crate::parameters::MUTE).unwrap();
            lane.parameters.set(mute, 1.0);
        };
        let refusal = |change: &dyn Fn(&mut Node), in_section: bool, sound: Sound| {
            let mut section = Node::section(
                "par",
                vec![Node::lane("A", vec![]), Node::lane("B", vec![])],
            );
            change(&mut section);
            let (amp, lane) = (Node::block("amp"), section.children[0].id);
            let selected = if in_section { lane } else { amp.id };
            let mut session = Session::new(Chain::new(vec![amp, section]).unwrap());
            session.select(Some(selected));
            let tabs = local(session);
            let situation = Situation {
                tabs: &tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound,
                output_cut: false,
            };
            situation.hindrance(CommandId::MatchLanes)
        };
        let playing = Sound::Local(State::Running);
        assert_eq!(refusal(&|_| {}, true, playing), None);
        assert_eq!(
            refusal(&|_| {}, true, Sound::Local(State::Stopped)),
            Some(Hindrance::SoundStopped)
        );
        assert_eq!(refusal(&|_| {}, false, playing), Some(Hindrance::NoSection));
        assert_eq!(
            refusal(&|section| section.bypassed = true, true, playing),
            Some(Hindrance::SectionBypassed)
        );
        assert_eq!(
            refusal(&|section| mute(&mut section.children[0]), true, playing),
            Some(Hindrance::TooFewLanes)
        );
        assert_eq!(
            refusal(
                &|section| section.children[1].bypassed = true,
                true,
                playing
            ),
            Some(Hindrance::TooFewLanes)
        );
    }

    /// The chain's commands keep the session's answer, and every other command without a
    /// condition can always act.
    #[test]
    fn the_chain_commands_follow_the_session_and_the_others_always_act() {
        let conditional = [
            CommandId::SignOutTone3000,
            CommandId::LoadModel,
            CommandId::ImpulseResponse,
            CommandId::RemoveImpulseResponse,
            CommandId::RemoveLoopModel,
            CommandId::OpenNamMeter,
            CommandId::CloseTab,
            CommandId::PanLeft,
            CommandId::PanRight,
            CommandId::CentrePan,
            CommandId::Tuner,
            CommandId::CheckInputLevel,
            CommandId::CheckOutputLevel,
            CommandId::CorrectOutput,
            CommandId::MatchLanes,
            CommandId::TonicByEar,
            CommandId::SaveBlockPreset,
            CommandId::LoadBlockPreset,
            CommandId::ResetSettings,
            CommandId::NextProject,
            CommandId::PreviousProject,
        ];
        let session = Session::new(Chain::empty());
        let tabs = local(session.clone());
        for command in Registry::standard(1, Platform::Windows).commands() {
            let id = command.id;
            if conditional.contains(&id) || matches!(id, CommandId::GoToTab(n) if n > 1) {
                continue;
            }
            let expected = (!session.available(id)).then_some(Hindrance::Chain);
            assert_eq!(hindrance(&tabs, id), expected, "{id:?}");
        }
    }

    #[test]
    fn each_refusal_says_why_and_the_others_run_or_stay_silent() {
        with_locale("en", || {
            assert_eq!(
                Hindrance::NotNam.refusal().as_deref(),
                Some("This block is not a NAM block.")
            );
            assert_eq!(
                Hindrance::TakesNoImpulseResponse.refusal().as_deref(),
                Some("This block does not take an impulse response.")
            );
            assert_eq!(
                Hindrance::Tab(TabError::LocalTab).refusal().as_deref(),
                Some("The local tab does not close.")
            );
            assert_eq!(
                Hindrance::SignedOut.refusal().as_deref(),
                Some("Not signed in to TONE3000.")
            );
            assert!(Hindrance::Remote.refusal().is_some());
            for silent in [Hindrance::Chain, Hindrance::Feature] {
                assert_eq!(silent.refusal(), None, "{silent:?}");
            }
        });
    }

    /// Setting the tonic by ear needs a harmonizer selected that plays, the sound of its tab, its
    /// output heard and no file tried; the menu, the palette and the key all read it here.
    #[test]
    fn the_tonic_by_ear_needs_a_harmonizer_that_plays_and_the_sound() {
        use crate::preview::{Preview, Trial};
        let harmonizer = Node::block_of(Processor::Harmonizer, "H");
        let (voice, boost) = (harmonizer.id, Node::block_of(Processor::Gain, "B"));
        let other = boost.id;
        let mut lane = Node::lane("L", vec![Node::block_of(Processor::Harmonizer, "In")]);
        lane.bypassed = true;
        let laned = lane.children[0].id;
        let section = Node::section("S", vec![lane, Node::lane("M", vec![])]);
        let mut tabs = local(Session::new(
            Chain::new(vec![harmonizer, boost, section]).unwrap(),
        ));
        let refusal = |tabs: &Tabs<()>, sound: Sound, output_cut: bool| {
            Situation {
                tabs,
                signed_in: false,
                meter_open: false,
                update: UpdateState::Idle,
                features: None,
                engine_missing: false,
                neighbours: &|| None,
                sound,
                output_cut,
            }
            .hindrance(CommandId::TonicByEar)
        };
        let running = Sound::Local(State::Running);
        let select = |tabs: &mut Tabs<()>, id: Option<NodeId>| {
            tabs.current_mut().session_mut().select(id);
        };
        select(&mut tabs, None);
        assert_eq!(refusal(&tabs, running, false), Some(Hindrance::NoBlock));
        select(&mut tabs, Some(other));
        assert_eq!(
            refusal(&tabs, running, false),
            Some(Hindrance::NotHarmonizer)
        );
        select(&mut tabs, Some(laned));
        assert_eq!(
            refusal(&tabs, running, false),
            Some(Hindrance::HarmonizerBypassed)
        );
        select(&mut tabs, Some(voice));
        assert_eq!(refusal(&tabs, running, false), None);
        assert_eq!(refusal(&tabs, Sound::Instance(Some(true)), false), None);
        assert_eq!(
            refusal(&tabs, Sound::Local(State::Stopped), false),
            Some(Hindrance::SoundStopped)
        );
        assert_eq!(
            refusal(&tabs, Sound::Instance(Some(false)), false),
            Some(Hindrance::HostStopped)
        );
        assert_eq!(refusal(&tabs, running, true), Some(Hindrance::OutputCut));
        let trial = Trial::Silent {
            reason: String::new(),
        };
        tabs.current_mut()
            .session_mut()
            .set_preview(Some(Preview::new(other, false, trial)));
        assert_eq!(refusal(&tabs, running, false), Some(Hindrance::Previewing));
        with_locale("fr", || {
            assert_eq!(
                [Hindrance::NotHarmonizer, Hindrance::HarmonizerBypassed]
                    .map(|h| h.refusal().unwrap()),
                [
                    "Ce bloc n’est pas un harmoniseur.",
                    "Cet harmoniseur est désactivé, ou bien sa voie ou sa section l’est. Il doit être actif pour reconnaître votre note.",
                ]
            );
        });
    }

    /// A key that refuses in silence would seem to do nothing, and Minimal is the default level.
    #[test]
    fn each_refusal_is_said_at_the_minimal_level() {
        for hindrance in [
            Hindrance::NoBlock,
            Hindrance::NotNam,
            Hindrance::TakesNoImpulseResponse,
            Hindrance::NoImpulseResponse,
            Hindrance::NotDelay,
            Hindrance::NoLoopModel,
            Hindrance::NotHarmonizer,
            Hindrance::HarmonizerBypassed,
            Hindrance::AlreadyReset { preset: true },
            Hindrance::AlreadyReset { preset: false },
            Hindrance::NoLane,
            Hindrance::NoSection,
            Hindrance::SectionBypassed,
            Hindrance::TooFewLanes,
            Hindrance::NoLaneToPasteAfter,
            Hindrance::SectionOffTheFirstLevel,
            Hindrance::NoRoomForALane,
            Hindrance::SectionInParallel,
            Hindrance::AtTheTop(NodeKind::Block),
            Hindrance::AtTheBottom(NodeKind::Section),
            Hindrance::Remote,
            Hindrance::Tab(TabError::LocalTab),
            Hindrance::Tab(TabError::NoSuchTab(4)),
            Hindrance::SignedOut,
            Hindrance::Update(UpdateState::Running),
            Hindrance::NoTuner,
            Hindrance::SoundStopped,
            Hindrance::DeviceAwaited,
            Hindrance::HostStopped,
            Hindrance::OutputCut,
            Hindrance::Previewing,
        ] {
            assert_eq!(
                hindrance.announcement().map(Announcement::minimum),
                Some(Verbosity::Minimal),
                "{hindrance:?}"
            );
        }
    }

    /// Resetting a block's settings needs a block whose settings differ from those it would put
    /// back, and says which these are when they are already in place.
    #[test]
    fn resetting_the_settings_needs_a_block_that_is_not_already_reset() {
        use crate::parameters::{self, find};
        use crate::session::ParameterAddress;
        let mut eq = Node::block_of(Processor::Equalizer, "eq");
        let lane = Node::lane("A", vec![]);
        let lane_id = lane.id;
        let mut session = Session::new(
            Chain::new(vec![
                eq.clone(),
                Node::section("par", vec![lane, Node::lane("B", vec![])]),
            ])
            .unwrap(),
        );
        let already = |session: &Session, preset| {
            assert_eq!(
                hindrance(&local(session.clone()), CommandId::ResetSettings),
                Some(Hindrance::AlreadyReset { preset })
            );
        };
        already(&session, false);
        session.select(None);
        assert_eq!(
            hindrance(&local(session.clone()), CommandId::ResetSettings),
            Some(Hindrance::NoBlock)
        );
        session.select(Some(lane_id));
        assert_eq!(
            hindrance(&local(session.clone()), CommandId::ResetSettings),
            Some(Hindrance::NoBlock)
        );
        let gain = find(&eq, parameters::EQUALIZER_GAIN[0]).unwrap();
        eq.parameters.set(gain, 4.0);
        let mut session = Session::new(Chain::new(vec![eq.clone()]).unwrap());
        assert_eq!(
            hindrance(&local(session.clone()), CommandId::ResetSettings),
            None
        );
        let list = ParameterAddress {
            node: eq.id,
            id: parameters::EQUALIZER_PRESET,
        };
        session.set_parameter(list, 2.0).unwrap();
        already(&session, true);
        with_locale("fr", || {
            for (preset, text) in [
                (
                    true,
                    "Les réglages du bloc sont déjà ceux de son préréglage.",
                ),
                (false, "Les réglages du bloc sont déjà ceux de départ."),
            ] {
                let said = Hindrance::AlreadyReset { preset }.refusal();
                assert_eq!(said.as_deref(), Some(text));
            }
        });
    }

    #[test]
    fn a_preset_is_saved_from_or_loaded_on_a_block_and_added_anywhere() {
        let (mut session, _, level) = blocks();
        for selected in [session.selection(), Some(level)] {
            session.select(selected);
            let tabs = local(session.clone());
            for id in [
                CommandId::SaveBlockPreset,
                CommandId::LoadBlockPreset,
                CommandId::AddFromPreset,
            ] {
                assert_eq!(hindrance(&tabs, id), None, "{id:?}");
            }
        }
        session.select(None);
        let tabs = local(session);
        for id in [CommandId::SaveBlockPreset, CommandId::LoadBlockPreset] {
            assert_eq!(hindrance(&tabs, id), Some(Hindrance::NoBlock), "{id:?}");
        }
        for id in [CommandId::AddFromPreset, CommandId::OpenPresetsFolder] {
            assert_eq!(hindrance(&tabs, id), None, "{id:?}");
        }
    }
}
