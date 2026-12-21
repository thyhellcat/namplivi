//! The test sound of "Audio configuration…": how it plays with the choices the window shows.

use super::{AudioConfiguration, State, Transport};

/// How the test sound plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    /// Over what the open device plays: the sound passes, with the choices shown applied.
    OverTheChain,
    /// Alone, on the device opened for it with the choices shown, the chain silent; the device then
    /// goes back to what it was.
    Alone,
}

/// How the test sound plays now, the configuration `applied` and the choices `shown` in the window.
pub fn play(
    transport: &Transport,
    applied: &AudioConfiguration,
    shown: &AudioConfiguration,
) -> Play {
    if shown == applied && transport.state() == State::Running {
        Play::OverTheChain
    } else {
        Play::Alone
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Outcome, Request};

    fn applied() -> AudioConfiguration {
        AudioConfiguration {
            driver: "Volt".into(),
            ..AudioConfiguration::default()
        }
    }

    #[test]
    fn the_test_sound_plays_in_every_state_alone_unless_the_choices_shown_pass_the_sound() {
        let other = AudioConfiguration {
            output_left: 2,
            ..applied()
        };
        let mut transport = Transport::default();
        // Stopped.
        assert_eq!(play(&transport, &applied(), &applied()), Play::Alone);
        let Outcome { generation, .. } = transport.request(Request::Toggle, true);
        // Starting.
        assert_eq!(play(&transport, &applied(), &applied()), Play::Alone);
        transport.started(generation, 0);
        assert_eq!(play(&transport, &applied(), &applied()), Play::OverTheChain);
        // Choices not applied.
        assert_eq!(play(&transport, &applied(), &other), Play::Alone);
        // The output cut by the emergency mute.
        transport.request(Request::Mute, true);
        assert_eq!(play(&transport, &applied(), &applied()), Play::Alone);
    }
}
