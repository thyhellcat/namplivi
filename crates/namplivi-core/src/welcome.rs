//! The welcome message: the essentials in a few short lines, shown once at a first launch and at
//! any time by its command. One line holds one idea, short enough not to wrap in the window: a
//! screen reader reads it line by line.

use crate::commands::{CommandId, Registry};
use crate::supplied;
use crate::text::{fill, t};

/// The message, the commands' chords as `registry` holds them.
pub fn text(registry: &Registry) -> String {
    let with_chord = |line: String, id: CommandId| {
        let chord = registry.get(id).chord.expect("a command with a chord");
        fill(&line, &[&chord.written(registry.platform())])
    };
    [
        t("Welcome to Namplivi."),
        with_chord(
            // TRANSLATORS: In the lines of this message, {0} is a shortcut, such as "F5" or "Ctrl+B".
            t("{0} starts or stops the sound."),
            CommandId::AudioToggle,
        ),
        fill(
            // TRANSLATORS: {0} is the name of an example chain.
            &t("At the first launch, the chain {0} is open: it already has a clean amp."),
            &[supplied::starting_chain_name()],
        ),
        with_chord(t("{0} adds a block to the chain."), CommandId::Add),
        with_chord(
            t("On a NAM block, {0} chooses the model: the amp or pedal it plays."),
            CommandId::LoadModel,
        ),
        t("Enter on a block goes to its settings, Escape goes back to the block."),
        with_chord(
            // TRANSLATORS: "examples" is the folder's own name: it stays as it is.
            t("{0} opens a chain. The example chains are in the examples folder."),
            CommandId::OpenProject,
        ),
        with_chord(t("{0} opens the tuner."), CommandId::Tuner),
        with_chord(t("{0} says the help for where you are."), CommandId::Help),
        with_chord(
            t("{0} pressed twice also shows every command."),
            CommandId::Help,
        ),
        with_chord(
            t("{0} opens the search palette: type a word to find a command."),
            CommandId::Palette,
        ),
        with_chord(
            t("{0} opens the manual in your web browser."),
            CommandId::Manual,
        ),
        t("The Help menu shows this message again."),
        t("Enter or Escape closes it."),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chord::Chord;
    use crate::platform::Platform;
    use crate::text::with_locale;

    const NAMED: [CommandId; 8] = [
        CommandId::AudioToggle,
        CommandId::Add,
        CommandId::LoadModel,
        CommandId::OpenProject,
        CommandId::Tuner,
        CommandId::Help,
        CommandId::Palette,
        CommandId::Manual,
    ];

    #[test]
    fn the_message_names_each_commands_chord_on_windows_and_on_a_mac() {
        for platform in [Platform::Windows, Platform::Mac] {
            let registry = Registry::standard(1, platform);
            with_locale("en", || {
                let text = text(&registry);
                for id in NAMED {
                    let chord = registry.get(id).chord.expect("a chord");
                    let written = chord.written(platform);
                    assert!(text.contains(&format!("{written} ")), "{written} in {text}");
                }
                assert!(!text.contains("{0}"), "{text}");
            });
        }
    }

    /// Each in its turn, so that no chord of the message is written by hand.
    #[test]
    fn a_chord_changed_in_the_registry_changes_the_message() {
        let standard = Registry::standard(1, Platform::Windows);
        with_locale("en", || {
            for id in NAMED {
                let mut commands = standard.commands().to_vec();
                let command = commands.iter_mut().find(|c| c.id == id).expect("named");
                let before = command.chord.expect("a chord").written(Platform::Windows);
                command.chord = Some(Chord::parse("Ctrl+Alt+F9").expect("a chord"));
                let changed = Registry::new(commands, Platform::Windows).expect("a free chord");
                let text = text(&changed);
                assert!(text.contains("Ctrl+Alt+F9 "), "{id:?}: {text}");
                let kept = text.split([' ', '\n']).any(|word| word == before);
                assert!(!kept, "{id:?}: {text}");
            }
        });
    }
}
