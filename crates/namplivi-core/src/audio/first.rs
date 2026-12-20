//! The devices a first launch proposes in "Audio configuration…", before any was applied: an audio
//! interface before what comes with the computer or passes the sound between programs.

use super::AudioConfiguration;
use super::start::DeviceFacts;
use crate::settings::Settings;

/// How likely a device is to be where a guitar is plugged in, the likeliest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Preference {
    Interface,
    BuiltIn,
    Other,
}

/// The ASIO drivers no interface's maker gives: they drive any Windows device, or pass the sound
/// between programs, as parts of their names in lower case.
const GENERIC_DRIVERS: [&str; 9] = [
    "asio4all",
    "flexasio",
    "generic low latency",
    "built-in asio",
    "magix low latency",
    "realtek",
    "voicemeeter",
    "jackrouter",
    "rearoute",
];

/// An ASIO driver's, by its name, the one thing known of it before it is loaded.
pub fn of_driver(name: &str) -> Preference {
    let name = name.to_lowercase();
    if GENERIC_DRIVERS.iter().any(|part| name.contains(part)) {
        Preference::Other
    } else {
        Preference::Interface
    }
}

/// A Core Audio device's.
pub fn of_device(facts: DeviceFacts) -> Preference {
    if facts.built_in {
        Preference::BuiltIn
    } else if facts.external {
        Preference::Interface
    } else {
        Preference::Other
    }
}

/// `names`, the preferred first, those alike in the system's order.
fn preferred(names: &[String], preference: impl Fn(&str) -> Preference) -> Vec<String> {
    let mut names = names.to_vec();
    names.sort_by_key(|name| preference(name));
    names
}

/// The configuration a first launch proposes: [`AudioConfiguration::first_launch`] on the devices
/// that play and those that record, each by its preference.
pub fn proposed(
    outputs: &[String],
    inputs: &[String],
    of_output: impl Fn(&str) -> Preference,
    of_input: impl Fn(&str) -> Preference,
) -> AudioConfiguration {
    AudioConfiguration::first_launch(&preferred(outputs, of_output), &preferred(inputs, of_input))
}

/// "Audio configuration…" was opened once on this computer.
const OPENED: &str = "audio_configuration_opened";

/// Whether this is a first launch: no configuration was ever applied, and the window that chooses
/// one was never open.
pub fn is_first_launch(settings: &Settings, applied: bool) -> bool {
    !applied && settings.value(OPENED).is_none()
}

/// Keeps that the window was open. Whether the settings changed.
pub fn keep_opened(settings: &mut Settings) -> bool {
    let new = settings.value(OPENED).is_none();
    if new {
        settings.set_value(OPENED, "yes");
    }
    new
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    /// The driver proposed among `drivers`, the input and the output at once.
    fn driver(drivers: &[&str]) -> String {
        let drivers = names(drivers);
        let proposed = proposed(&drivers, &drivers, of_driver, of_driver);
        assert_eq!(proposed.input_device, None);
        assert_eq!(
            (
                proposed.input_channel,
                proposed.output_left,
                proposed.output_right
            ),
            (0, 0, 1)
        );
        proposed.driver
    }

    #[test]
    fn an_interfaces_asio_driver_is_proposed_before_the_generic_ones() {
        assert_eq!(driver(&["FlexASIO"]), "FlexASIO");
        assert_eq!(
            driver(&["ASIO4ALL v2", "FlexASIO", "Focusrite USB ASIO"]),
            "Focusrite USB ASIO"
        );
        assert_eq!(
            driver(&[
                "Generic Low Latency ASIO Driver",
                "Yamaha Steinberg USB ASIO"
            ]),
            "Yamaha Steinberg USB ASIO"
        );
        assert_eq!(driver(&["RME Fireface", "Audient USB"]), "RME Fireface");
        assert_eq!(driver(&["FlexASIO", "ASIO4ALL v2"]), "FlexASIO");
        assert_eq!(driver(&["FlexASIO", "ReaRoute ASIO (x64)"]), "FlexASIO");
        assert_eq!(driver(&[]), "");
    }

    /// The input and the output proposed on a Mac among `devices`: name, preference, whether it
    /// records, whether it plays.
    fn devices(devices: &[(&str, Preference, bool, bool)]) -> (String, String) {
        let of = |name: &str| devices.iter().find(|d| d.0 == name).expect("listed").1;
        let list = |keep: fn(&(&str, Preference, bool, bool)) -> bool| -> Vec<String> {
            let kept = devices.iter().filter(|d| keep(d));
            kept.map(|d| d.0.to_string()).collect()
        };
        let proposed = proposed(&list(|d| d.3), &list(|d| d.2), of, of);
        (proposed.input().to_string(), proposed.driver.clone())
    }

    #[test]
    fn a_mac_proposes_its_interface_then_its_own_devices_then_the_others() {
        use Preference::*;
        let microphone = ("MacBook Pro Microphone", BuiltIn, true, false);
        let speakers = ("MacBook Pro Speakers", BuiltIn, false, true);
        let virtual_cable = ("BlackHole 2ch", Other, true, true);
        let interface = ("Scarlett 2i2 USB", Interface, true, true);
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            devices(&[virtual_cable, microphone, speakers, interface]),
            pair("Scarlett 2i2 USB", "Scarlett 2i2 USB")
        );
        assert_eq!(
            devices(&[virtual_cable, microphone, speakers]),
            pair("MacBook Pro Microphone", "MacBook Pro Speakers")
        );
        assert_eq!(
            devices(&[virtual_cable]),
            pair("BlackHole 2ch", "BlackHole 2ch")
        );
    }

    #[test]
    fn a_device_is_judged_by_where_it_is() {
        let facts = |built_in, external| DeviceFacts {
            built_in,
            external,
            source: None,
        };
        assert_eq!(of_device(facts(false, true)), Preference::Interface);
        assert_eq!(of_device(facts(true, false)), Preference::BuiltIn);
        assert_eq!(of_device(facts(false, false)), Preference::Other);
    }

    #[test]
    fn a_launch_is_the_first_until_a_configuration_was_applied_or_its_window_open() {
        let mut settings = Settings::default();
        assert!(is_first_launch(&settings, false));
        assert!(!is_first_launch(&settings, true));
        assert!(keep_opened(&mut settings));
        assert!(!keep_opened(&mut settings));
        assert!(!is_first_launch(
            &Settings::parse(&settings.to_text()),
            false
        ));
    }
}
