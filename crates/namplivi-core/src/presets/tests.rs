use super::*;
use crate::kept_files::fingerprint;
use crate::parameters::{self, Kind};

/// An empty folder of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("namplivi-presets-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Where `preset` was written as `name`, in its type's folder of `root`.
fn saved_in(root: &Path, name: &str, preset: &Preset) -> PathBuf {
    let path = folder_of(root, preset.processor).join(format!("{name}.{EXTENSION}"));
    save(&path, preset).unwrap();
    path
}

/// A file holding `content` at `path`, and its fingerprint.
fn file(path: &Path, content: &[u8]) -> String {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
    fingerprint(content)
}

fn model_at(path: &Path) -> ModelAsset {
    ModelAsset {
        sha256: file(path, b"{\"model\": 1}"),
        path: path.display().to_string(),
        assumed_sample_rate: None,
        submodel: Some(2),
    }
}

fn response_at(path: &Path) -> ImpulseResponseAsset {
    ImpulseResponseAsset {
        sha256: file(path, b"RIFF cab"),
        path: path.display().to_string(),
        sample_rate: 48_000,
        channels: 1,
        frames: 4800,
        cabinet: true,
    }
}

/// A value of `descriptor` other than its default.
fn other_value(descriptor: &parameters::Descriptor) -> f64 {
    match descriptor.kind {
        Kind::Choice(values) => *values.iter().find(|v| **v != descriptor.default).unwrap(),
        Kind::Boolean => 1.0 - descriptor.default,
        Kind::Continuous | Kind::Whole if descriptor.maximum != descriptor.default => {
            descriptor.maximum
        }
        Kind::Continuous | Kind::Whole => descriptor.minimum,
        Kind::FolderModel => unreachable!("no block holds it"),
    }
}

/// A block of `processor` named `name`, every setting it shows away from its default, with a
/// model and an impulse response where it takes them, the files in `files`.
fn set_block(processor: Processor, name: &str, files: &Path) -> Node {
    let mut block = Node::block_of(processor, name);
    for descriptor in parameters::for_node(&block) {
        block.parameters.set(descriptor, other_value(descriptor));
    }
    if processor.takes_model() && processor != Processor::Gain {
        block.model = Some(model_at(&files.join("Models").join("Tape.nam")));
    }
    if processor.takes_impulse_response() {
        block.impulse_response = Some(response_at(&files.join("IR").join("Cab.wav")));
    }
    block
}

fn value(node: &Node, id: &str) -> f64 {
    node.parameters
        .value(parameters::find(node, id).expect("a setting of the node"))
}

#[test]
fn a_block_of_each_type_is_saved_and_loaded_with_the_same_settings_and_files() {
    let root = scratch("round-trip");
    // A folder of the user's, which is not the presets folder.
    let folder = root.join("Gigs").join("June");
    for processor in Processor::ALL {
        let saved = set_block(processor, "mine", &root);
        let path = folder.join("My sound.namplivi-preset");
        save(&path, &Preset::of(&saved).unwrap()).unwrap();
        let checked = check(load(&path).unwrap());
        assert_eq!(checked.set_aside, [], "{processor:?}");
        let target = Node::block_of(processor, "target");
        let loaded = checked.applied_to(&target).unwrap();
        for descriptor in parameters::for_node(&Node::block_of(processor, "")) {
            assert_eq!(
                value(&loaded, descriptor.id),
                other_value(descriptor),
                "{processor:?} {}",
                descriptor.id
            );
        }
        assert_eq!(loaded.model, saved.model, "{processor:?}");
        assert_eq!(loaded.impulse_response, saved.impulse_response);
    }
}

/// A compressor's settings follow its type: a Studio preset loaded on a Pedal compressor brings
/// the type and the Studio settings, whatever order the file lists them in.
#[test]
fn a_studio_compressor_preset_loaded_on_a_pedal_compressor_shows_its_studio_settings() {
    let root = scratch("compressor");
    let mut studio = Node::block_of(Processor::Compressor, "comp");
    let kind = parameters::find(&studio, parameters::COMPRESSOR_TYPE).unwrap();
    studio.parameters.set(kind, parameters::STUDIO);
    let threshold = parameters::find(&studio, parameters::COMPRESSOR_THRESHOLD).unwrap();
    studio.parameters.set(threshold, -30.0);
    let path = saved_in(&root, "Squash", &Preset::of(&studio).unwrap());

    let pedal = Node::block_of(Processor::Compressor, "pedal");
    assert!(!parameters::is_studio_compressor(&pedal));
    let loaded = check(load(&path).unwrap()).applied_to(&pedal).unwrap();
    assert!(parameters::is_studio_compressor(&loaded));
    let shown: Vec<&str> = parameters::for_node(&loaded).iter().map(|d| d.id).collect();
    assert!(
        shown.contains(&parameters::COMPRESSOR_THRESHOLD),
        "{shown:?}"
    );
    assert_eq!(value(&loaded, parameters::COMPRESSOR_THRESHOLD), -30.0);
}

#[test]
fn a_preset_holds_its_format_its_type_its_settings_and_its_files_with_their_fingerprints() {
    let root = scratch("written");
    let mut echo = set_block(Processor::Delay, "echo", &root);
    echo.bypassed = true;
    let folder = root.join("Presets").join("Delay");
    let written = to_json(&Preset::of(&echo).unwrap(), &folder);
    let document: Value = serde_json::from_slice(&written).unwrap();
    let keys: Vec<&str> = document
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "impulseResponse",
            "model",
            "outputModeChosen",
            "parameters",
            "processor",
            "version"
        ]
    );
    assert_eq!(document["version"], 2);
    assert_eq!(document["processor"], "delay");
    assert_eq!(document["parameters"][parameters::DELAY_TIME], 2000);
    assert_eq!(document["model"]["path"], "../../Models/Tape.nam");
    assert_eq!(
        document["model"]["sha256"],
        echo.model.as_ref().unwrap().sha256
    );
}

#[test]
fn a_preset_with_a_blocks_identity_an_unknown_field_or_an_unread_format_is_refused() {
    let folder = scratch("refused");
    let good = to_json(
        &Preset::of(&Node::block_of(Processor::Reverb, "r")).unwrap(),
        &folder,
    );
    assert!(parse(&good, &folder).is_ok());
    let text = String::from_utf8(good).unwrap();
    for (from, to) in [
        (
            "{\n",
            "{\"id\": \"2f1c6a0e-8b7d-4c3a-9e21-5d4f6a7b8c90\",\n",
        ),
        ("{\n", "{\"name\": \"r\",\n"),
        ("{\n", "{\"bypassed\": false,\n"),
        ("{\n", "{\"children\": [],\n"),
        ("\"processor\": \"reverb\",", ""),
        ("\"processor\": \"reverb\"", "\"processor\": \"phaser\""),
        (
            "\"parameters\": {}",
            "\"parameters\": {\"delay.time.ms\": 300}",
        ),
    ] {
        let edited = text.replacen(from, to, 1);
        assert_ne!(edited, text);
        assert!(
            matches!(
                parse(edited.as_bytes(), &folder),
                Err(PresetError::Damaged(_))
            ),
            "{edited}"
        );
    }
    for (version, refusal) in [
        (
            0,
            "This preset is in a format too old for this version of Namplivi, which no longer reads it.",
        ),
        (
            3,
            "This preset comes from a later version of Namplivi, whose format this one does not know.",
        ),
    ] {
        let edited = text.replacen("\"version\": 2", &format!("\"version\": {version}"), 1);
        let error = parse(edited.as_bytes(), &folder).expect_err("refused");
        assert_eq!(
            crate::text::with_locale("en", || error.text()),
            refusal,
            "version {version}"
        );
    }
    // A convolution cannot play without its file.
    let convolution = text.replacen("\"reverb\"", "\"convolution\"", 1);
    assert!(matches!(
        parse(convolution.as_bytes(), &folder),
        Err(PresetError::Damaged(_))
    ));
}

#[test]
fn a_preset_of_the_first_format_keeps_a_raw_chosen_by_hand_and_takes_no_other_mode_as_chosen() {
    let folder = scratch("first-format");
    let older = |chosen: bool, mode: u8| {
        let text = format!(
            r#"{{"version": 1, "processor": "nam", "parameters": {{"nam.output.mode": {mode}}},
                "model": null, "impulseResponse": null, "rawOutputChosen": {chosen}}}"#
        );
        parse(text.as_bytes(), &folder).unwrap()
    };
    assert!(older(true, 0).output_mode_chosen);
    for mode in [0, 1] {
        assert!(!older(false, mode).output_mode_chosen);
    }
    // Saved again, in this format.
    let chosen = older(true, 0);
    let written = to_json(&chosen, &folder);
    let document: Value = serde_json::from_slice(&written).unwrap();
    assert_eq!(document["outputModeChosen"], true);
    assert_eq!(parse(&written, &folder).unwrap(), chosen);
}

#[test]
fn loading_keeps_the_blocks_identity_name_and_bypass_and_refuses_another_type() {
    let root = scratch("kept");
    let preset = Preset::of(&set_block(Processor::Reverb, "hall", &root)).unwrap();
    let checked = check(preset);
    let mut target = Node::block_of(Processor::Reverb, "My room");
    target.bypassed = true;
    let loaded = checked.applied_to(&target).unwrap();
    assert_eq!(
        (loaded.id, loaded.name.as_str(), loaded.bypassed),
        (target.id, "My room", true)
    );
    assert_ne!(loaded.parameters, target.parameters);

    for other in [Processor::Delay, Processor::Nam, Processor::Gain] {
        assert_eq!(checked.applied_to(&Node::block_of(other, "x")), None);
    }
    let lane = Node::lane("A", vec![]);
    assert_eq!(checked.applied_to(&lane), None);
}

#[test]
fn a_missing_or_changed_file_is_set_aside_and_the_rest_applies() {
    let root = scratch("set-aside");
    let saved = set_block(Processor::Nam, "amp", &root);
    let path = saved_in(
        &root.join("Presets"),
        "Crunch",
        &Preset::of(&saved).unwrap(),
    );
    let model = saved.model.clone().unwrap();
    let response = saved.impulse_response.clone().unwrap();
    std::fs::remove_file(&model.path).unwrap();
    std::fs::write(&response.path, b"another cabinet").unwrap();

    let checked = check(load(&path).unwrap());
    assert_eq!(
        checked.set_aside,
        [
            SetAside {
                resource: Resource::Model,
                path: model.path.clone(),
                why: Why::MissingOrChanged,
            },
            SetAside {
                resource: Resource::ImpulseResponse,
                path: response.path.clone(),
                why: Why::MissingOrChanged,
            },
        ]
    );
    // The block keeps its own files; the settings apply.
    let mut target = Node::block("amp");
    let own = model_at(&root.join("own.nam"));
    target.model = Some(own.clone());
    let loaded = checked.applied_to(&target).unwrap();
    assert_eq!(loaded.model, Some(own));
    assert_eq!(loaded.impulse_response, None);
    assert_eq!(loaded.parameters, saved.parameters);
    // A new block has none of them.
    let added = checked.new_block("Crunch").unwrap();
    assert_eq!((added.model, added.impulse_response), (None, None));
    assert_eq!(added.parameters, saved.parameters);

    let said: Vec<String> = checked
        .set_aside
        .iter()
        .map(|s| crate::text::with_locale("fr", || s.text()))
        .collect();
    assert_eq!(
        said,
        [
            "Le modèle du préréglage Tape.nam est absent ou a changé : il a été écarté.",
            "La réponse impulsionnelle du préréglage Cab.wav est absente ou a changé : elle a été écartée.",
        ]
    );
}

#[test]
fn a_convolution_preset_without_its_file_adds_no_block() {
    let root = scratch("convolution");
    let saved = set_block(Processor::Convolution, "cab", &root);
    let path = saved_in(&root.join("Presets"), "Cab", &Preset::of(&saved).unwrap());
    std::fs::remove_file(&saved.impulse_response.as_ref().unwrap().path).unwrap();
    let checked = check(load(&path).unwrap());
    assert_eq!(checked.new_block("Cab"), None);
    // Loaded on a convolution block, the block keeps its own file.
    let own = response_at(&root.join("own.wav"));
    let target = Node::convolution("room", own.clone());
    assert_eq!(
        checked.applied_to(&target).unwrap().impulse_response,
        Some(own)
    );
}

#[test]
fn the_presets_folder_has_one_subfolder_per_type_named_in_english() {
    let root = Path::new("/Documents/Namplivi/Presets");
    let folders: Vec<PathBuf> = Processor::ALL
        .into_iter()
        .map(|p| crate::text::with_locale("fr", || folder_of(root, p)))
        .collect();
    let expected = [
        "NAM",
        "Boost",
        "Delay",
        "Reverb",
        "Modulation",
        "Compressor",
        "Noise gate",
        "Convolution",
        "Equalizer",
        "Stereo widener",
        "Pitch",
        "Harmonizer",
    ];
    assert_eq!(
        folders,
        expected.map(|name| root.join(name)).to_vec(),
        "every type, untranslated"
    );
}

#[test]
fn a_preset_is_named_after_its_block_as_a_file_every_system_takes() {
    for (block, file) in [
        ("solo echo", "solo echo.namplivi-preset"),
        ("AC30/Twin: 1", "AC30_Twin_ 1.namplivi-preset"),
        ("v1.5", "v1.5.namplivi-preset"),
    ] {
        assert_eq!(proposed_file(block), file);
        assert_eq!(name_of(Path::new(file)).len(), block.len());
    }
    // The browser lists no file without the presets' extension.
    for (chosen, written) in [
        ("a/hall.namplivi-preset", "a/hall.namplivi-preset"),
        ("a/hall", "a/hall.namplivi-preset"),
        ("a/v1.5", "a/v1.5.namplivi-preset"),
    ] {
        assert_eq!(save_path(Path::new(chosen)), Path::new(written));
    }
}

#[test]
fn the_details_give_the_type_of_block_and_the_files_the_preset_loads() {
    let root = scratch("details");
    let details = |processor| {
        let preset = Preset::of(&set_block(processor, "x", &root)).unwrap();
        let path = saved_in(&root, "x", &preset);
        crate::text::with_locale("en", || PresetInfo::read(&path).unwrap().details())
    };
    assert_eq!(
        details(Processor::Nam),
        "Block type: NAM\nModel: Tape.nam\nImpulse response: Cab.wav"
    );
    assert_eq!(
        details(Processor::Convolution),
        "Block type: Convolution\nImpulse response: Cab.wav"
    );
    assert_eq!(details(Processor::Reverb), "Block type: Reverb");
}

/// What a model file at `asset` declares: its rate, and three sizes if `asset` names one.
fn facts(asset: &ModelAsset, rate: Option<f64>) -> crate::model::ModelInfo {
    let size = crate::model::ModelSize {
        sample_rate: rate,
        ..Default::default()
    };
    crate::model::ModelInfo {
        path: asset.path.clone(),
        sha256: asset.sha256.clone(),
        sample_rate: rate,
        sizes: if asset.submodel.is_some() {
            vec![size; 3]
        } else {
            Vec::new()
        },
        submodel: asset.submodel.map(|_| 2),
        ..Default::default()
    }
}

fn nam_preset(root: &Path) -> (Checked, ModelAsset) {
    let saved = set_block(Processor::Nam, "amp", root);
    let path = saved_in(
        &root.join("Presets"),
        "Crunch",
        &Preset::of(&saved).unwrap(),
    );
    (check(load(&path).unwrap()), saved.model.unwrap())
}

#[test]
fn a_presets_model_at_the_chains_rate_plays_with_its_size() {
    let root = scratch("rate-same");
    let (mut checked, model) = nam_preset(&root);
    let consents = crate::model::Consents::default();
    assert_eq!(
        checked.admit_model(Some(&facts(&model, Some(48_000.0))), &consents),
        None
    );
    assert_eq!(checked.set_aside, []);
    let added = checked.new_block("Crunch").unwrap();
    assert_eq!(added.model.as_ref().map(|m| m.submodel), Some(Some(2)));
    assert_eq!(added.model.unwrap().assumed_sample_rate, None);
}

#[test]
fn a_presets_model_of_another_rate_is_set_aside_and_said() {
    let root = scratch("rate-other");
    let (mut checked, model) = nam_preset(&root);
    let consents = crate::model::Consents::default();
    assert_eq!(
        checked.admit_model(Some(&facts(&model, Some(44_100.0))), &consents),
        None
    );
    let added = checked.new_block("Crunch").unwrap();
    assert_eq!(added.model, None);
    let said: Vec<String> = checked
        .set_aside
        .iter()
        .map(|s| crate::text::with_locale("en", || s.text()))
        .collect();
    assert_eq!(
        said,
        [
            "The preset's model Tape.nam declares 44100 Hz, not the chain's 48000 Hz: it was set aside."
        ]
    );
}

#[test]
fn a_presets_model_of_unknown_rate_needs_the_users_agreement() {
    let root = scratch("rate-unknown");
    let (checked, model) = nam_preset(&root);
    let unknown = facts(&model, None);
    let mut consents = crate::model::Consents::default();

    // Not agreed: set aside, the rest applies.
    let mut refused = checked.clone();
    assert_eq!(refused.admit_model(Some(&unknown), &consents), Some(48_000));
    refused.model_not_agreed();
    assert_eq!(refused.new_block("Crunch").unwrap().model, None);
    let said = crate::text::with_locale("en", || refused.set_aside[0].text());
    assert_eq!(
        said,
        "The preset's model Tape.nam does not declare its sample rate, which was not agreed to: it was set aside."
    );

    // Agreed once: it plays at the chain's rate, and the next time asks nothing.
    consents.grant(&model.sha256, 48_000);
    let mut agreed = checked.clone();
    assert_eq!(agreed.admit_model(Some(&unknown), &consents), None);
    let played = agreed.new_block("Crunch").unwrap().model.unwrap();
    assert_eq!(played.assumed_sample_rate, Some(48_000));
    assert_eq!(agreed.set_aside, []);
}

#[test]
fn a_presets_model_that_cannot_be_read_is_set_aside() {
    let root = scratch("rate-unread");
    let (mut checked, _) = nam_preset(&root);
    assert_eq!(
        checked.admit_model(None, &crate::model::Consents::default()),
        None
    );
    assert_eq!(checked.set_aside.len(), 1);
    assert_eq!(checked.new_block("Crunch").unwrap().model, None);
}

/// A preset saved before its type had a list opens on Custom settings, with its values.
#[test]
fn a_preset_saved_before_its_type_had_a_list_opens_on_custom_settings_with_its_values() {
    let folder = scratch("before-lists");
    let older = |processor: &str, parameters: &str| {
        let text = format!(
            r#"{{"version": 2, "processor": "{processor}", "parameters": {{{parameters}}},
                "model": null, "impulseResponse": null, "outputModeChosen": false}}"#
        );
        parse(text.as_bytes(), &folder).unwrap()
    };
    let cases = [
        (
            "gain",
            r#""boost.type": 1, "gain.db": 9"#,
            parameters::BOOST_PRESET,
            (parameters::GAIN, 9.0),
        ),
        (
            "modulation",
            r#""modulation.type": 3, "modulation.rate.hz": 0.3"#,
            parameters::MODULATION_PRESET,
            (parameters::MODULATION_RATE, 0.3),
        ),
        (
            "noise-gate",
            r#""gate.threshold.db": -55"#,
            parameters::GATE_PRESET,
            (parameters::GATE_THRESHOLD, -55.0),
        ),
        (
            "equalizer",
            r#""equalizer.band5.db": 3"#,
            parameters::EQUALIZER_PRESET,
            (parameters::EQUALIZER_GAIN[4], 3.0),
        ),
        (
            "stereo-widener",
            r#""widener.width.percent": 80"#,
            parameters::WIDENER_PRESET,
            (parameters::WIDENER_WIDTH, 80.0),
        ),
        (
            "harmonizer",
            r#""harmonizer.tonic": 9, "harmonizer.interval": 6"#,
            parameters::HARMONIZER_PRESET,
            (parameters::HARMONIZER_INTERVAL, 6.0),
        ),
    ];
    for (processor, values, list, (id, value)) in cases {
        let preset = older(processor, values);
        let block = check(preset).new_block("fx").unwrap();
        let read = |id| {
            block
                .parameters
                .value(parameters::find(&block, id).unwrap())
        };
        assert_eq!(read(list), parameters::CUSTOM, "{processor}");
        assert_eq!(read(id), value, "{processor}");
    }
}

/// A block preset as Namplivi 0.2.0 wrote it for a compressor on Pedal whose list was left on a studio
/// preset.
#[test]
fn a_compressors_preset_whose_list_is_of_the_other_type_loads_on_custom_settings() {
    let file = include_bytes!("../../tests/fixtures/compressor-preset-0.2.0.json");
    let preset = parse(file, &scratch("other-type")).unwrap();
    let block = check(preset).new_block("Comp").unwrap();
    let read = |id| {
        let setting = parameters::find(&block, id).unwrap();
        block.parameters.value(setting)
    };
    assert_eq!(read(parameters::COMPRESSOR_PRESET), parameters::CUSTOM);
    assert_eq!(read(parameters::COMPRESSOR_TYPE), parameters::PEDAL);
    assert_eq!(read(parameters::PEDAL_SUSTAIN), 6.0);
    assert_eq!(read(parameters::COMPRESSOR_THRESHOLD), -30.0);
}

/// A pitch shifter's preset saved before its list existed loads on Custom settings with its
/// values, even on a block whose list was on a preset.
#[test]
fn a_pitch_preset_saved_before_the_list_loads_on_custom_settings_with_its_values() {
    let folder = scratch("pitch-before-list");
    let older = br#"{"version": 2, "processor": "pitch", "outputModeChosen": false,
        "parameters": {"pitch.semitones": -12, "pitch.window.ms": 40, "pitch.mix.percent": 40},
        "model": null, "impulseResponse": null}"#;
    let preset = parse(older, &folder).unwrap();
    let mut target = Node::block_of(Processor::Pitch, "x");
    let list = parameters::find(&target, parameters::PITCH_PRESET).unwrap();
    target.parameters.set(list, 4.0);
    parameters::follow(&mut target, parameters::PITCH_PRESET, 4.0);
    let loaded = check(preset).applied_to(&target).unwrap();
    assert_eq!(value(&loaded, parameters::PITCH_PRESET), 0.0);
    assert_eq!(value(&loaded, parameters::PITCH_SHIFT), -12.0);
    assert_eq!(value(&loaded, parameters::PITCH_WINDOW), 40.0);
    assert_eq!(value(&loaded, parameters::PITCH_MIX), 40.0);
}

/// A reverb preset written before the reverb had its list of presets: loaded, the list is on
/// Custom settings, and every value is the file's.
#[test]
fn a_reverb_preset_saved_before_its_list_loads_on_custom_settings_with_its_values() {
    let folder = scratch("reverb-before-list");
    let text = r#"{"version": 2, "processor": "reverb",
        "parameters": {"reverb.type": 3, "reverb.decay.percent": 50, "reverb.damping.percent": 40,
                       "reverb.mix.percent": 35, "reverb.width.percent": 60},
        "model": null, "impulseResponse": null, "outputModeChosen": false}"#;
    let preset = parse(text.as_bytes(), &folder).unwrap();
    let mut target = Node::block_of(Processor::Reverb, "verb");
    parameters::preset_list(Processor::Reverb)
        .unwrap()
        .apply(&mut target, parameters::LARGE_PLATE);
    let loaded = check(preset).applied_to(&target).unwrap();
    assert_eq!(
        value(&loaded, parameters::REVERB_PRESET),
        parameters::CUSTOM
    );
    assert_eq!(value(&loaded, parameters::REVERB_TYPE), parameters::SPRING);
    assert_eq!(value(&loaded, parameters::REVERB_DECAY), 50.0);
    assert_eq!(value(&loaded, parameters::REVERB_DAMPING), 40.0);
    assert_eq!(value(&loaded, parameters::REVERB_MIX), 35.0);
    assert_eq!(value(&loaded, parameters::REVERB_WIDTH), 60.0);
}
