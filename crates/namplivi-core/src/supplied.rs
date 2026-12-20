//! The amplifier models Namplivi comes with, held in the executable: no installer, bundle or
//! archive has a file of them to carry. Their authors' licence lets anyone pass them on; its text
//! is in the third-party licences (`about`).
//!
//! The engine takes a model by its path: one that is used is copied to the files Namplivi keeps
//! (`kept_files`), as a model that came inside a project is.

use std::io;

use crate::chain::{Chain, Node};
use crate::kept_files::KeptFiles;
use crate::model::ModelAsset;
use crate::parameters;
use crate::session::give_model;

/// A model Namplivi comes with.
pub struct SuppliedModel {
    /// The amplifier's name, the same in every language. A copy's file is named after it: the name
    /// a model declares in its file can be another's.
    pub name: &'static str,
    /// The fingerprint of `content`.
    pub sha256: &'static str,
    /// The size played, of a file that holds several: the largest.
    pub size: Option<u8>,
    /// The output volume its block starts at, in decibels: at the common loudness alone, hard
    /// playing goes over the output's ceiling, which cuts it. RiffSmith Clean, the one that keeps
    /// the strokes' height, sets the guitar amplifiers' on the engine's reference recording, and
    /// the others follow it, to stay as loud. The bass ones are set on recordings of basses, whose
    /// lowest notes the common loudness counts for little.
    volume: f64,
    content: &'static [u8],
}

macro_rules! content {
    ($file:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/amps/",
            $file
        ))
    };
}

pub static RIFFSMITH_CLEAN: SuppliedModel = SuppliedModel {
    name: "RiffSmith Clean",
    sha256: "433f93c73abfc86b1ab46adc8ec7e0eaa46a7286727708880c285c10a1642741",
    size: Some(1),
    volume: -7.0,
    content: content!("riffsmith-clean.nam"),
};
pub static RIFFSMITH_DISTORTED: SuppliedModel = SuppliedModel {
    name: "RiffSmith Distorted",
    sha256: "ec52e16296f96fdd1d07d1aaa699e33e17df253f026f785f135080e1eb5db007",
    size: Some(1),
    volume: -7.0,
    content: content!("riffsmith-distorted.nam"),
};
pub static RIFFSMITH_BASS_CLEAN: SuppliedModel = SuppliedModel {
    name: "RiffSmith Bass Clean",
    sha256: "af11453ec552c93acc9cf2de76de56b730a3cad4c18bffba9a71b9b84ca7eff6",
    size: Some(1),
    volume: -11.0,
    content: content!("riffsmith-bass-clean.nam"),
};
pub static RIFFSMITH_BASS_DISTORTED: SuppliedModel = SuppliedModel {
    name: "RiffSmith Bass Distorted",
    sha256: "88e43dad1b88d423857b2c45e34241af74dc56e8ab5526efa327523a70d7b58e",
    size: Some(1),
    volume: -7.0,
    content: content!("riffsmith-bass-distorted.nam"),
};
pub static JCM800_CLEAN: SuppliedModel = SuppliedModel {
    name: "Marshall JCM800 Clean",
    sha256: "6316c68fac161bd36daf597728fc6b862e9050033dec11ebd478b932738edb03",
    size: None,
    volume: -7.0,
    content: content!("jcm800-clean.nam"),
};
pub static PEAVEY_5150: SuppliedModel = SuppliedModel {
    name: "Peavey 5150",
    sha256: "7ed5566dcac6e0c0e2b51cbf9ecc2ee0bac7c331f853939c3404953fe25ae201",
    size: None,
    volume: -7.0,
    content: content!("peavey-5150.nam"),
};
pub static FENDER_DELUXE_REVERB: SuppliedModel = SuppliedModel {
    name: "Fender Deluxe Reverb",
    sha256: "2d2d744516dc0197737a2c5001010429692d4cb20d72b08264781de626fcf4ca",
    size: Some(1),
    volume: -7.0,
    content: content!("fender-deluxe-reverb.nam"),
};

impl SuppliedModel {
    /// The model as a block takes it, its file copied among `kept` the first time.
    pub fn asset(&self, kept: &KeptFiles) -> io::Result<ModelAsset> {
        let path = kept.keep(self.sha256, self.name, "nam", || {
            Some(self.content.to_vec())
        })?;
        Ok(ModelAsset {
            path: path.display().to_string(),
            sha256: self.sha256.into(),
            assumed_sample_rate: None,
            submodel: self.size,
        })
    }

    /// A NAM block that plays the model, named after it, as choosing the model in a browser sets
    /// one: an amplifier with its cabinet, brought to the common loudness, then lowered so that hard
    /// playing is not cut.
    pub fn block(&self, kept: &KeptFiles) -> io::Result<Node> {
        let mut block = Node::block(self.name);
        give_model(&mut block, self.asset(kept)?, Some("amp_cab"));
        let volume = parameters::find(&block, parameters::OUTPUT_GAIN).expect("a NAM block");
        block.parameters.set(volume, self.volume);
        Ok(block)
    }
}

/// The chain of a start with none to reopen: one clean amplifier, so that a guitar is heard right
/// away, at a quiet level.
pub fn starting_chain(kept: &KeptFiles) -> io::Result<Chain> {
    let amplifier = RIFFSMITH_CLEAN.block(kept)?;
    Ok(Chain::new(vec![amplifier]).expect("one block is a chain"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kept_files::read_unchanged;
    use std::path::Path;

    #[test]
    fn the_starting_chain_is_the_clean_amplifier_alone_and_nothing_to_protect() {
        use crate::project::{Document, Project};
        let folder =
            std::env::temp_dir().join(format!("namplivi-starting-chain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let chain = starting_chain(&KeptFiles::new(folder.clone())).unwrap();
        let [amplifier] = chain.roots() else {
            panic!("{chain:?}");
        };
        assert_eq!(amplifier.name, "RiffSmith Clean");
        assert!(!amplifier.bypassed);
        let model = amplifier.model.as_ref().expect("its model");
        assert_eq!(model.sha256, RIFFSMITH_CLEAN.sha256);
        assert_eq!(model.assumed_sample_rate, None);
        let project = Project { chain };
        let document = Document::supplied(project.clone());
        assert!(!document.is_modified(&project));
        assert!(document.is_modified(&Project::default()));
        assert_eq!(document.path(), None);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_supplied_model_is_copied_once_under_its_amplifiers_name_and_again_if_the_copy_changes() {
        let folder =
            std::env::temp_dir().join(format!("namplivi-supplied-models-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let kept = KeptFiles::new(folder.clone());
        for model in [
            &RIFFSMITH_CLEAN,
            &RIFFSMITH_DISTORTED,
            &RIFFSMITH_BASS_CLEAN,
            &RIFFSMITH_BASS_DISTORTED,
            &JCM800_CLEAN,
            &PEAVEY_5150,
            &FENDER_DELUXE_REVERB,
        ] {
            let asset = model.asset(&kept).unwrap();
            let path = Path::new(&asset.path);
            assert_eq!(
                path,
                folder
                    .join(model.sha256)
                    .join(format!("{}.nam", model.name))
            );
            assert!(read_unchanged(path, model.sha256).is_some(), "{path:?}");
            let written = path.metadata().unwrap().modified().unwrap();
            assert_eq!(model.asset(&kept).unwrap(), asset);
            assert_eq!(path.metadata().unwrap().modified().unwrap(), written);
            std::fs::write(path, "damaged").unwrap();
            assert_eq!(model.asset(&kept).unwrap(), asset);
            assert!(read_unchanged(path, model.sha256).is_some(), "{path:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
