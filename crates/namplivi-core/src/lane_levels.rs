//! The levels of a section's lanes matched, so that they can be compared fairly: each lane that plays
//! gets the volume that brings it to their mean level, from what a listening heard of them.

use crate::chain::{Node, NodeId, NodeKind};
use crate::levels::LaneLevel;
use crate::listening::Heard;
use crate::parameters::{self, Descriptor};
use crate::session::Session;
use crate::text::{fill, t};

/// A lane under this loudness gives nothing to match: BS.1770's own limit of silence.
const SILENT_LUFS: f64 = -70.0;

/// The section whose lanes the command matches: the one selected, or that holds the selection.
pub fn section(session: &Session) -> Option<&Node> {
    let chain = session.chain();
    let mut node = session.selected()?;
    while node.kind != NodeKind::Section {
        node = chain.node(chain.locate(node.id)?.parent?)?;
    }
    Some(node)
}

/// The lanes of `section` the command matches: those that are active and not muted. A lane that
/// only another one's solo silences is one of them.
pub fn matched(section: &Node) -> impl Iterator<Item = &Node> {
    section.children.iter().filter(|lane| {
        let muted = parameters::find(lane, parameters::MUTE)
            .is_some_and(|mute| lane.parameters.value(mute) != 0.0);
        !lane.bypassed && !muted
    })
}

/// What the command makes of one lane.
#[derive(Clone, Debug, PartialEq)]
struct Lane {
    id: NodeId,
    name: String,
    /// Its volume before and after; `None`: nothing was heard of it, and it stays as it is.
    volume: Option<(f64, f64)>,
    /// The volume stops at its limit, short of the mean level.
    limited: bool,
}

/// The volumes that match the lanes of a section.
#[derive(Clone, Debug, PartialEq)]
pub struct Matching {
    lanes: Vec<Lane>,
}

impl Matching {
    /// The volumes that bring the lanes of `section` to the mean of their levels as heard, their
    /// volumes included; `None` when fewer than two of them were heard.
    pub fn of(section: &Node, heard: &Heard) -> Option<Matching> {
        let lanes: Vec<(&Node, &Descriptor, Option<f64>)> = matched(section)
            .filter_map(|lane| {
                let loudness = heard.lanes.get(&lane.id).and_then(LaneLevel::loudness);
                Some((
                    lane,
                    parameters::find(lane, parameters::GAIN)?,
                    loudness.filter(|loudness| *loudness > SILENT_LUFS),
                ))
            })
            .collect();
        let levels: Vec<f64> = lanes
            .iter()
            .filter_map(|(lane, volume, loudness)| {
                Some((*loudness)? + lane.parameters.value(volume))
            })
            .collect();
        if levels.len() < 2 {
            return None;
        }
        let mean = levels.iter().sum::<f64>() / levels.len() as f64;
        let lanes = lanes
            .into_iter()
            .map(|(lane, volume, loudness)| {
                // In tenths, the volume's own step.
                let wanted = loudness.map(|loudness| ((mean - loudness) * 10.0).round() / 10.0);
                let to = wanted.map(|wanted| wanted.clamp(volume.minimum, volume.maximum));
                Lane {
                    id: lane.id,
                    name: lane.name.clone(),
                    volume: to.map(|to| (lane.parameters.value(volume), to)),
                    limited: to != wanted,
                }
            })
            .collect();
        Some(Matching { lanes })
    }

    /// The volumes to set: those that change.
    pub fn volumes(&self) -> Vec<(NodeId, f64)> {
        self.lanes
            .iter()
            .filter_map(|lane| Some((lane.id, lane.volume?)))
            .filter(|(_, (from, to))| from != to)
            .map(|(id, (_, to))| (id, to))
            .collect()
    }

    /// What was set: each lane with its volume, one at its limit or not heard said so.
    pub fn text(&self, session: &Session) -> String {
        let all_heard = self.lanes.iter().all(|lane| lane.volume.is_some());
        let any_limited = self.lanes.iter().any(|lane| lane.limited);
        if self.volumes().is_empty() && all_heard && !any_limited {
            return t("The lanes are already at the same level.");
        }
        let list = crate::text::list(self.lanes.iter().map(|lane| {
            let Some((_, to)) = lane.volume else {
                return fill(&t("{0} not heard"), &[&lane.name]);
            };
            let volume = session
                .chain()
                .node(lane.id)
                .and_then(|node| parameters::find(node, parameters::GAIN))
                .map(|volume| volume.format(to))
                .unwrap_or_default();
            let template = if lane.limited {
                // TRANSLATORS: A lane's name, then its volume, which cannot go further.
                t("{0} at {1}, its limit")
            } else {
                // TRANSLATORS: A lane's name, then its volume.
                t("{0} at {1}")
            };
            fill(&template, &[&lane.name, &volume])
        }));
        fill(
            // TRANSLATORS: {0} lists the lanes, each with its new volume.
            &t("Lane volumes set: {0}."),
            &[&list],
        )
    }
}

/// The button that runs the command, the first control after the chain on a lane.
pub fn button_text() -> String {
    t("Match the lane levels")
}

/// What the command asks as it starts to listen.
pub fn play_text() -> String {
    t("Play.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::Chain;
    use crate::commands::CommandId;
    use crate::text::with_locale;
    use std::collections::HashMap;

    fn lane(name: &str, volume: f64) -> Node {
        let mut lane = Node::lane(name, vec![]);
        let gain = parameters::find(&lane, parameters::GAIN).unwrap();
        lane.parameters.set(gain, volume);
        lane
    }

    fn set(node: &mut Node, id: &str, value: f64) {
        let descriptor = parameters::find(node, id).unwrap();
        node.parameters.set(descriptor, value);
    }

    /// A session on a section of `lanes`, selected.
    fn session(lanes: Vec<Node>) -> Session {
        let section = Node::section("Parallel", lanes);
        let id = section.id;
        let mut session = Session::new(Chain::new(vec![section]).unwrap());
        session.select(Some(id));
        session
    }

    /// One second heard of each lane, at these loudnesses; BS.1770's offset aside, -20 LUFS is an
    /// energy of a hundredth a frame.
    fn heard(session: &Session, loudness: &[f64]) -> Heard {
        let lanes = &section(session).unwrap().children;
        let lanes: HashMap<NodeId, LaneLevel> = lanes
            .iter()
            .zip(loudness)
            .map(|(lane, loudness)| {
                let energy = 48_000.0 * 10f64.powf((loudness + 0.691) / 10.0);
                let level = LaneLevel {
                    energy,
                    frames: 48_000,
                };
                (lane.id, level)
            })
            .collect();
        Heard {
            lanes,
            ..Heard::default()
        }
    }

    fn matching(session: &Session, loudness: &[f64]) -> Option<Matching> {
        Matching::of(section(session).unwrap(), &heard(session, loudness))
    }

    fn volumes_of(session: &Session) -> Vec<f64> {
        section(session)
            .unwrap()
            .children
            .iter()
            .map(|lane| {
                let gain = parameters::find(lane, parameters::GAIN).unwrap();
                lane.parameters.value(gain)
            })
            .collect()
    }

    /// -20 and -30 LUFS with volumes of 0 and 2 dB are heard at -20 and -28: their mean is -24.
    #[test]
    fn two_lanes_of_different_levels_go_to_their_mean_in_one_undo_step() {
        let mut session = session(vec![lane("Voie 1", 0.0), lane("Voie 2", 2.0)]);
        let matching = matching(&session, &[-20.0, -30.0]).unwrap();
        assert!(session.set_lane_volumes(&matching.volumes()));
        assert_eq!(volumes_of(&session), [-4.0, 6.0]);
        with_locale("fr", || {
            assert_eq!(
                matching.text(&session),
                "Volumes des voies réglés : Voie 1 à -4 dB ; Voie 2 à 6 dB."
            );
        });
        assert!(session.undo());
        assert_eq!(volumes_of(&session), [0.0, 2.0]);
        assert!(!session.available(CommandId::Undo), "one step");
        assert!(session.redo());
        assert_eq!(volumes_of(&session), [-4.0, 6.0]);
    }

    #[test]
    fn muted_and_bypassed_lanes_are_left_out_of_the_mean_and_as_they_are() {
        let mut lanes = vec![
            lane("Voie 1", 0.0),
            lane("Voie 2", 0.0),
            lane("Voie 3", 1.0),
            lane("Voie 4", 3.0),
        ];
        set(&mut lanes[2], parameters::MUTE, 1.0);
        lanes[3].bypassed = true;
        // Silenced by the solo of the first alone, the second is still matched.
        set(&mut lanes[0], parameters::SOLO, 1.0);
        let mut session = session(lanes);
        let matching = matching(&session, &[-20.0, -23.0, -50.0, -10.0]).unwrap();
        assert!(session.set_lane_volumes(&matching.volumes()));
        assert_eq!(volumes_of(&session), [-1.5, 1.5, 1.0, 3.0]);
        with_locale("fr", || {
            assert_eq!(
                matching.text(&session),
                "Volumes des voies réglés : Voie 1 à -1,5 dB ; Voie 2 à 1,5 dB."
            );
        });
    }

    /// 60 dB apart, the volume would go 30 dB up, past its limit of 24.
    #[test]
    fn a_lane_at_the_limit_of_its_volume_is_said_and_so_is_one_not_heard() {
        let mut session = session(vec![
            lane("Voie 1", 0.0),
            lane("Voie 2", 0.0),
            lane("Voie 3", 0.0),
        ]);
        let matching = matching(&session, &[-5.0, -65.0, -90.0]).unwrap();
        assert!(session.set_lane_volumes(&matching.volumes()));
        assert_eq!(volumes_of(&session), [-30.0, 24.0, 0.0]);
        with_locale("fr", || {
            assert_eq!(
                matching.text(&session),
                "Volumes des voies réglés : Voie 1 à -30 dB ; Voie 2 à 24 dB, sa limite ; Voie 3 non entendue."
            );
        });
    }

    #[test]
    fn lanes_already_at_one_level_change_nothing_and_one_heard_alone_gives_no_result() {
        let mut session = session(vec![lane("Voie 1", 0.0), lane("Voie 2", -6.0)]);
        let same = matching(&session, &[-26.0, -20.02]).unwrap();
        assert!(!session.set_lane_volumes(&same.volumes()));
        assert!(!session.available(CommandId::Undo));
        with_locale("fr", || {
            assert_eq!(same.text(&session), "Les voies sont déjà au même niveau.");
        });
        assert_eq!(matching(&session, &[-20.0, -90.0]), None);
        assert_eq!(matching(&session, &[]), None);
    }

    #[test]
    fn the_section_is_the_one_that_holds_the_selection() {
        let drive = Node::block("drive");
        let first = Node::lane("A", vec![drive.clone()]);
        let parallel = Node::section("par", vec![first.clone(), Node::lane("B", vec![])]);
        let amp = Node::block("amp");
        let mut session = Session::new(Chain::new(vec![amp.clone(), parallel.clone()]).unwrap());
        for (selected, expected) in [
            (Some(parallel.id), Some(parallel.id)),
            (Some(first.id), Some(parallel.id)),
            (Some(drive.id), Some(parallel.id)),
            (Some(amp.id), None),
            (None, None),
        ] {
            session.select(selected);
            assert_eq!(section(&session).map(|s| s.id), expected);
        }
    }
}
