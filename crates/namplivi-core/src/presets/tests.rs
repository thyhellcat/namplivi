use super::*;
use crate::kept_files::{KeptFiles, fingerprint};
use crate::parameters::{self, Kind};

/// Whether `entry` is a preset of the user's.
fn saved(entry: &Entry) -> bool {
    matches!(entry.source, Source::File(_))
}

/// An empty folder of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("namplivi-presets-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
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
    let presets = root.join("Presets");
    for processor in Processor::ALL {
        let saved = set_block(processor, "mine", &root);
        let path = save(&presets, "My sound", &Preset::of(&saved).unwrap()).unwrap();
        assert_eq!(path, path_of(&presets, processor, "My sound"));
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
    let path = save(&root, "Squash", &Preset::of(&studio).unwrap()).unwrap();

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
    let path = save(
        &root.join("Presets"),
        "Crunch",
        &Preset::of(&saved).unwrap(),
    )
    .unwrap();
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
    let path = save(&root.join("Presets"), "Cab", &Preset::of(&saved).unwrap()).unwrap();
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
    ];
    assert_eq!(
        folders,
        expected.map(|name| root.join(name)).to_vec(),
        "every type, untranslated"
    );
}

#[test]
fn the_saved_presets_are_listed_by_type_then_by_name_and_only_their_own_files() {
    crate::text::with_locale("en", || {
        let root = scratch("listed");
        for (processor, name) in [
            (Processor::Reverb, "plate"),
            (Processor::Delay, "slap"),
            (Processor::Reverb, "Hall"),
        ] {
            save(
                &root,
                name,
                &Preset::of(&Node::block_of(processor, "x")).unwrap(),
            )
            .unwrap();
        }
        std::fs::write(folder_of(&root, Processor::Delay).join("notes.txt"), "x").unwrap();
        std::fs::write(
            folder_of(&root, Processor::Delay).join("old.namplivi-delay"),
            "x",
        )
        .unwrap();
        let listed: Vec<(Processor, String)> = list(&root)
            .into_iter()
            .filter(saved)
            .map(|e| (e.processor, e.name))
            .collect();
        assert_eq!(
            listed,
            [
                (Processor::Delay, "slap".to_string()),
                (Processor::Reverb, "Hall".to_string()),
                (Processor::Reverb, "plate".to_string()),
            ]
        );
        assert!(!of_type(&root, Processor::Nam).iter().any(saved));
        assert!(!list(&root.join("missing")).iter().any(saved));
    });
}

#[test]
fn a_preset_name_must_be_a_block_name_a_file_name_can_hold() {
    crate::text::with_locale("en", || {
        assert_eq!(checked_preset_name("  solo echo "), Ok("solo echo".into()));
        for refused in [
            "",
            "a/b",
            "a\\b",
            "why?",
            "x:y",
            "end.",
            "a\nb",
            &"x".repeat(121),
        ] {
            assert!(checked_preset_name(refused).is_err(), "{refused:?}");
        }
    });
}

#[test]
fn add_from_a_preset_offers_all_then_every_type_the_engine_plays_even_without_a_preset() {
    // The bits of api.h: reverb 128, noise gate 1024.
    let some = crate::block_types::addable(Some(crate::features::Features(128 | 1024)));
    crate::text::with_locale("fr", || {
        let offered: Vec<(Option<Processor>, String)> =
            type_choices(&crate::block_types::addable(None));
        assert_eq!(
            offered,
            [
                (None, "Tout"),
                (Some(Processor::Nam), "NAM"),
                (Some(Processor::Gain), "Boost"),
                (Some(Processor::Delay), "Delay"),
                (Some(Processor::Reverb), "Réverbération"),
                (Some(Processor::Modulation), "Modulation"),
                (Some(Processor::Compressor), "Compresseur"),
                (Some(Processor::NoiseGate), "Noise gate"),
                (Some(Processor::Convolution), "Convolution"),
                (Some(Processor::Equalizer), "Égaliseur"),
                (Some(Processor::StereoWidener), "Élargisseur stéréo"),
                (Some(Processor::Pitch), "Hauteur"),
            ]
            .map(|(p, s)| (p, s.to_string()))
        );
        assert_eq!(
            type_choices(&some),
            [
                (None, "Tout"),
                (Some(Processor::Nam), "NAM"),
                (Some(Processor::Gain), "Boost"),
                (Some(Processor::Reverb), "Réverbération"),
                (Some(Processor::NoiseGate), "Noise gate"),
            ]
            .map(|(p, s)| (p, s.to_string()))
        );
    });
}

#[test]
fn a_type_chosen_shows_its_presets_by_name_and_all_shows_each_with_its_type() {
    let root = scratch("chosen");
    for (processor, name) in [
        (Processor::Reverb, "plate"),
        (Processor::Delay, "slap"),
        (Processor::Reverb, "Hall"),
    ] {
        save(
            &root,
            name,
            &Preset::of(&Node::block_of(processor, "x")).unwrap(),
        )
        .unwrap();
    }
    let entries = crate::text::with_locale("en", || list(&root));
    let entries: Vec<Entry> = entries.into_iter().filter(saved).collect();
    let texts = |choice: Option<Processor>| -> Vec<(String, String)> {
        crate::text::with_locale("fr", || {
            shown(&entries, choice)
                .into_iter()
                .map(|(entry, text)| (entry.name, text))
                .collect()
        })
    };
    let pairs = |p: &[(&str, &str)]| -> Vec<(String, String)> {
        p.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    };
    assert_eq!(
        texts(Some(Processor::Reverb)),
        pairs(&[("Hall", "Hall"), ("plate", "plate")])
    );
    assert_eq!(texts(Some(Processor::Nam)), pairs(&[]));
    assert_eq!(
        texts(None),
        pairs(&[
            ("slap", "slap, Delay"),
            ("Hall", "Hall, Réverbération"),
            ("plate", "plate, Réverbération"),
        ])
    );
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
    let path = save(
        &root.join("Presets"),
        "Crunch",
        &Preset::of(&saved).unwrap(),
    )
    .unwrap();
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

#[test]
fn each_type_whose_sound_needs_no_file_has_two_or_three_supplied_presets_and_each_model_one() {
    crate::text::with_locale("en", || {
        let root = scratch("supplied");
        let kept = KeptFiles::new(root.join("kept"));
        for processor in Processor::ALL {
            let entries = of_type(&root, processor);
            let expected = match processor {
                Processor::Nam => 7..=7,
                Processor::Convolution => 0..=0,
                _ => 2..=3,
            };
            assert!(expected.contains(&entries.len()), "{entries:?}");
            assert_eq!(kinds(&root).contains(&processor), !entries.is_empty());
            for entry in &entries {
                let checked = check(entry.read(&kept).unwrap());
                assert_eq!(checked.preset.processor, processor, "{entry:?}");
                assert_eq!(checked.set_aside, [], "{entry:?}");
                let block = checked.new_block(&entry.name).unwrap();
                assert_ne!(
                    (&block.parameters, &block.model),
                    (
                        &Node::block_of(processor, "new").parameters,
                        &Node::block_of(processor, "new").model
                    ),
                    "{entry:?} changes the new block"
                );
                for descriptor in parameters::for_node(&block) {
                    let value = block.parameters.value(descriptor);
                    assert!(descriptor.is_valid(value), "{entry:?}: {}", descriptor.id);
                }
                Chain::new(vec![block]).unwrap();
            }
        }
    });
}

/// The format of a saved preset holds whatever a supplied one does.
#[test]
fn a_block_with_a_supplied_preset_is_saved_as_the_users_under_the_same_name_beside_it() {
    crate::text::with_locale("en", || {
        let root = scratch("supplied-saved");
        let kept = KeptFiles::new(root.join("kept"));
        let presets = root.join("Presets");
        for entry in list(&presets) {
            let preset = entry.read(&kept).unwrap();
            assert!(!path_of(&presets, entry.processor, &entry.name).exists());
            save(&presets, &entry.name, &preset).unwrap();
            let same: Vec<Entry> = of_type(&presets, entry.processor)
                .into_iter()
                .filter(|e| e.name == entry.name)
                .collect();
            assert_eq!(same.len(), 2, "{entry:?}");
            assert!(saved(&same[0]) && same[1] == entry, "{same:?}");
            assert_eq!(same[0].read(&kept).unwrap(), preset);
        }
    });
}

#[test]
fn the_supplied_presets_come_after_the_users_and_are_marked() {
    let root = scratch("supplied-listed");
    let reverb = Preset::of(&Node::block_of(Processor::Reverb, "x")).unwrap();
    save(&root, "zinc", &reverb).unwrap();
    let pitch = Preset::of(&Node::block_of(Processor::Pitch, "x")).unwrap();
    save(&root, "grave", &pitch).unwrap();
    crate::text::with_locale("en", || {
        let texts = |entries: &[Entry], choice| -> Vec<String> {
            shown(entries, choice).into_iter().map(|(_, t)| t).collect()
        };
        let reverbs = of_type(&root, Processor::Reverb);
        assert_eq!(
            texts(&reverbs, Some(Processor::Reverb)),
            [
                "zinc",
                "Large plate, supplied",
                "Small room, supplied",
                "Surf spring, supplied",
            ]
        );
        let every = texts(&list(&root), None);
        assert_eq!(
            every[..4],
            [
                "zinc, Reverb",
                "grave, Pitch",
                "Fender Deluxe Reverb, NAM, supplied",
                "Marshall JCM800 Clean, NAM, supplied",
            ]
        );
        assert_eq!(every.last().unwrap(), "Twelve strings, Pitch, supplied");
        assert_eq!(loaded_text(&reverbs[1].name), "Preset loaded: Large plate.");
    });
}

/// A name is the one a block added takes, and the one proposed when that block is saved.
#[test]
fn a_supplied_preset_has_in_each_language_a_name_of_its_own_that_a_saved_one_can_have() {
    for language in ["en", "de", "es", "fr", "it", "ja", "pt_BR"] {
        crate::text::with_locale(language, || {
            for processor in Processor::ALL {
                let names: Vec<String> = of_type(Path::new("missing"), processor)
                    .into_iter()
                    .map(|e| e.name)
                    .collect();
                let mut lower: Vec<String> = names.iter().map(|n| n.to_lowercase()).collect();
                lower.dedup();
                assert_eq!(lower.len(), names.len(), "{language}: {names:?}");
                for name in names {
                    assert_eq!(checked_preset_name(&name), Ok(name.clone()), "{language}");
                }
            }
        });
    }
}

#[test]
fn a_supplied_model_that_cannot_be_copied_refuses_the_preset_and_says_why() {
    crate::text::with_locale("en", || {
        let root = scratch("supplied-refused");
        std::fs::write(root.join("kept"), "a file where the folder would be").unwrap();
        let kept = KeptFiles::new(root.join("kept"));
        let amp = &of_type(&root, Processor::Nam)[0];
        assert!(matches!(amp.read(&kept), Err(PresetError::Read(_))));
        let room = &of_type(&root, Processor::Reverb)[0];
        assert!(room.read(&kept).is_ok(), "an effect needs no file");
    });
}
