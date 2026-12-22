//! What is on this disk of a tone, for the architecture chosen: what its row adds, and what the
//! download button of the list is called.

use std::collections::HashMap;
use std::path::Path;

use super::{Files, ToneFolder, downloaded_text};
use crate::text::t;
use crate::tone3000::tones::{Architecture, Tone};

/// The files of a tone on the disk, counted by architecture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    known: Vec<(Architecture, usize)>,
    /// Those whose record does not say it: a record of version 1, or a tone without any.
    unknown: usize,
}

impl Held {
    fn of(folder: &ToneFolder) -> Held {
        let present = folder.present();
        let mut held = Held::default();
        for model in &folder.record.models {
            if !present.contains(&model.id) {
                continue;
            }
            let Some(architecture) = model.architecture else {
                held.unknown += 1;
                continue;
            };
            match held.known.iter_mut().find(|(a, _)| *a == architecture) {
                Some((_, count)) => *count += 1,
                None => held.known.push((architecture, 1)),
            }
        }
        held
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty() && self.unknown == 0
    }

    /// What is there of what `tone` offers for `architecture`.
    pub fn stock(&self, tone: &Tone, architecture: Architecture) -> Stock {
        let others_offer_nothing = Architecture::ALL
            .iter()
            .filter(|a| **a != architecture)
            .all(|a| tone.count(*a) == Some(0));
        let (present, doubtful) = if !tone.is("nam") {
            let known: usize = self.known.iter().map(|(_, count)| count).sum();
            (known + self.unknown, 0)
        } else {
            let known = self
                .known
                .iter()
                .find(|(a, _)| *a == architecture)
                .map_or(0, |(_, count)| *count);
            if others_offer_nothing {
                (known + self.unknown, 0)
            } else {
                (known, self.unknown)
            }
        };
        match tone.count(architecture) {
            _ if present + doubtful == 0 => Stock::Nothing,
            Some(count) if present as u64 >= count => Stock::All,
            Some(_) if doubtful == 0 => Stock::Part(present),
            _ => Stock::Unsure(present + doubtful),
        }
    }
}

/// How much of what a tone offers is on the disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stock {
    #[default]
    Nothing,
    /// So many files, and others missing.
    Part(usize),
    All,
    /// So many files, and no way to tell without the list of the tone's models whether they are
    /// those the architecture chosen offers.
    Unsure(usize),
}

impl Stock {
    /// What the row of the tone adds, `count` being what the tone offers.
    pub fn row_text(self, count: Option<u64>, files: Files) -> Option<String> {
        match self {
            Stock::Nothing => None,
            Stock::All => Some(t("downloaded")),
            Stock::Part(present) => downloaded_text(present, count, files),
            Stock::Unsure(present) => downloaded_text(present, None, files),
        }
    }

    /// The name of the list's download button.
    pub fn button_text(self, files: Files) -> String {
        match self {
            // TRANSLATORS: The button that downloads the tone selected in the list, whole.
            Stock::Nothing | Stock::Unsure(_) => t("Download"),
            Stock::Part(_) => files.pick(
                t("Download the missing models"),
                t("Download the missing impulse responses"),
            ),
            // TRANSLATORS: The button that downloads the tone selected in the list, all of which
            // is on the disk already.
            Stock::All => t("Download again"),
        }
    }
}

/// What is asked before a download that replaces files.
pub fn replace_question(files: Files) -> String {
    files.pick(
        t("Replace the models of this tone that you already have?"),
        t("Replace the impulse responses of this tone that you already have?"),
    )
}

/// What is said of a tone that has no file to download for the architecture chosen.
pub fn nothing_to_download_text(files: Files) -> String {
    files.pick(
        t("This tone has no model to download."),
        t("This tone has no impulse response to download."),
    )
}

/// What each tone has on the disk under `root`, by tone identifier.
pub fn on_disk(root: &Path) -> HashMap<u64, Held> {
    ToneFolder::all(root)
        .into_iter()
        .map(|f| (f.record.tone, Held::of(&f)))
        .collect()
}
