//! The block presets in the window (`namplivi_core::presets`): the four commands of the Block
//! menu, the dialogs that save and choose a preset, and what each says.

use std::path::Path;

use namplivi_core::block_types::addable;
use namplivi_core::chain::NodeId;
use namplivi_core::paths::below;
use namplivi_core::presets::{self, Checked, Preset, PresetError, PresetInfo};

use super::folders::Kind;
use super::*;

/// The preset chosen in the browser, if any, the folder it was chosen from, and the tab whose
/// preview the caller ends.
struct Browsed {
    chosen: Option<(PresetInfo, PathBuf)>,
    /// Whether the browser set it on its block as it closed.
    taken: bool,
    tab: Option<InstanceId>,
}

impl MainWindow {
    fn presets_folder(&self) -> PathBuf {
        self.user_folders().presets
    }

    /// "Save block as preset…": the selected block's sound written where the system's save dialog
    /// says, which opens on the folder of the block's type and proposes the block's name. The dialog
    /// asks before a file is replaced.
    pub(super) fn save_block_preset(&self) {
        // Text typed in a setting is part of the sound to save; a refused one keeps the focus.
        if !self.accept_typed() {
            return;
        }
        let Some(block) = self.session.borrow().selected().cloned() else {
            return;
        };
        let Some(preset) = Preset::of(&block) else {
            return;
        };
        let folder = presets::folder_of(&self.presets_folder(), preset.processor);
        // A folder that cannot be made leaves the dialog where the system puts it.
        let _ = std::fs::create_dir_all(&folder);
        let origin = self.origin();
        let path = self.ask_where_to_save(
            CommandId::SaveBlockPreset,
            &folder.display().to_string(),
            &presets::proposed_file(&block.name),
            &presets::filter(),
            presets::save_path,
        );
        if let Some(path) = path {
            match presets::save(&path, &preset) {
                Ok(()) => {
                    app_log::write(LogKind::Event, &format!("preset saved: {}", path.display()));
                    self.announce(
                        Announcement::PresetSaved,
                        &presets::saved_text(&presets::name_of(&path)),
                        Priority::Ordinary,
                    );
                }
                Err(error) => self.preset_refused(&error),
            }
        }
        self.restore(origin);
    }

    /// "Load preset…": a preset chosen in the browser, then its sound given to the selected block,
    /// one undo step, a text typed in one of its settings given up; the focus goes back where it
    /// was, as [`MainWindow::focus_after_choice`] says. A preset of another type is refused, which
    /// is said. A file it names that is missing or changed is set aside and said.
    pub(super) fn load_block_preset(&self) {
        self.browsing(|| self.load_block_preset_browsing());
    }

    fn load_block_preset_browsing(&self) {
        let Some((id, processor)) = self
            .session
            .borrow()
            .selected()
            .map(|n| (n.id, n.processor))
        else {
            return;
        };
        let usual = presets::folder_of(&self.presets_folder(), processor);
        let folder = self.start_folder_in(Kind::Preset, None, &usual);
        let origin = self.origin();
        let browsed = self.browse_presets(&folder, Some(id));
        let mut loaded = false;
        if let Some((info, folder)) = browsed.chosen {
            self.remember_folder(Kind::Preset, &folder);
            // Loaded while the trial still plays: the preset heard is the one set.
            loaded = browsed.taken || self.set_preset(id, processor, info);
        }
        self.end_preview(&browsed.tab);
        self.focus_after_choice(loaded, origin);
    }

    /// The preset `info` given to the block `id` of the type `processor`: whether it was.
    fn set_preset(&self, id: NodeId, processor: Processor, info: PresetInfo) -> bool {
        if info.preset.processor != processor {
            self.refuse_preset(&info.path, &presets::other_type_text(info.preset.processor));
            return false;
        }
        let checked = self.checked_preset(info.preset);
        self.apply_preset(id, &info.path, &checked)
    }

    /// As [`MainWindow::set_preset`], the browser still open: `false`, with nothing done nor said,
    /// for a preset of another type or a model whose rate the user has to agree to.
    pub(super) fn set_preset_unasked(&self, id: NodeId, info: &PresetInfo) -> bool {
        let of_its_type = self
            .session
            .borrow()
            .chain()
            .node(id)
            .is_some_and(|node| node.processor == info.preset.processor);
        if !of_its_type {
            return false;
        }
        let mut checked = presets::check(info.preset.clone());
        if self.preset_model_rate_to_agree(&mut checked).is_some() {
            return false;
        }
        self.log_set_aside(&checked);
        self.apply_preset(id, &info.path, &checked)
    }

    /// The sound of `checked`, read from `path`, given to the block `id`: whether it was.
    fn apply_preset(&self, id: NodeId, path: &str, checked: &Checked) -> bool {
        let name = presets::name_of(Path::new(path));
        if self.block_gone(id) {
            return false;
        }
        let plan = engine::snapshot(&self.session.borrow().heard());
        let changed = self.session.borrow_mut().load_preset(id, checked);
        self.page().settings().give_up_typed();
        self.show_chain();
        if changed {
            self.reload_if_changed(&plan);
        }
        let mut said = vec![presets::loaded_text(&name)];
        said.extend(checked.set_aside.iter().map(|s| s.text()));
        self.say_preset(checked, &said.join(" "), Announcement::PresetLoaded);
        true
    }

    /// "Add from preset…": a preset chosen in the browser, opened on the presets folder, whose
    /// subfolders are the types of block, then an active block with its sound added where Ctrl+B
    /// adds one, named after it, one undo step. The focus goes to the chain, or back where it was if
    /// none is added.
    pub(super) fn add_from_preset(&self) {
        self.browsing(|| self.add_from_preset_browsing());
    }

    fn add_from_preset_browsing(&self) {
        let folder = self.presets_folder();
        let origin = self.origin();
        let browsed = self.browse_presets(&folder, None);
        let added = browsed
            .chosen
            .is_some_and(|(info, _)| self.add_preset(info));
        self.end_preview(&browsed.tab);
        self.restore(if added { Origin::Chain } else { origin });
    }

    /// A block with the sound of the preset `info` added: whether it was. A refusal is said.
    fn add_preset(&self, info: PresetInfo) -> bool {
        let processor = info.preset.processor;
        if !addable(self.features()).contains(&processor) {
            self.refuse_preset(&info.path, &presets::unplayable_text(processor));
            return false;
        }
        let name = presets::name_of(Path::new(&info.path));
        let checked = self.checked_preset(info.preset);
        let plan = engine::snapshot(&self.session.borrow().heard());
        let block = self.session.borrow_mut().add_preset(&name, &checked);
        if block.is_none() {
            self.refuse_preset(&info.path, &presets::no_convolution_text());
            return false;
        }
        self.show_chain();
        self.reload_if_changed(&plan);
        let name = self
            .session
            .borrow()
            .selected()
            .map(|n| n.name.clone())
            .unwrap_or_default();
        // The tree says the block added: the journal and the log only.
        self.journal(&fill(
            &t("{0}: {1}."),
            &[&plain(&command_label(CommandId::AddFromPreset)), &name],
        ));
        if !checked.set_aside.is_empty() {
            let said: Vec<String> = checked.set_aside.iter().map(|s| s.text()).collect();
            self.say_preset(&checked, &said.join(" "), Announcement::PresetLoaded);
        }
        true
    }

    /// "Open the presets folder".
    pub(super) fn open_presets_folder(&self) {
        self.open_made_folder(&self.presets_folder());
    }

    /// The browser of presets on `folder`, each heard on the block `on`, or as a new block for
    /// `None`. Its box is remembered.
    fn browse_presets(&self, folder: &Path, on: Option<NodeId>) -> Browsed {
        let tab = self.current_instance();
        let previewer = Rc::new(preview::WholePreview::new(
            tab.clone(),
            preview::Tried::Preset(on),
        ));
        let choices = Choices::from_settings(&self.settings.borrow());
        let chosen = self.modal(|| {
            file_browser::show(
                &self.frame,
                FileKind::Preset,
                &folder.display().to_string(),
                None,
                choices,
                previewer.clone(),
                self.loudness.clone(),
            )
        });
        previewer.close();
        let taken = chosen.taken;
        self.keep_choices(choices, chosen.choices);
        let read = chosen.folder_read;
        let chosen = match chosen.file {
            Some(Facts::Preset(info)) => {
                let path = PathBuf::from(&info.path);
                // One chosen in the file dialog is in none of the folders read.
                let folder = read
                    .filter(|read| below(&path, read).is_some())
                    .or_else(|| path.parent().map(Path::to_path_buf));
                Some((info, folder.unwrap_or_default()))
            }
            _ => None,
        };
        Browsed { chosen, taken, tab }
    }

    /// `preset` with its files checked, and its model held to the sample-rate rule.
    fn checked_preset(&self, preset: Preset) -> Checked {
        let mut checked = presets::check(preset);
        self.admit_preset_model(&mut checked);
        self.log_set_aside(&checked);
        checked
    }

    fn log_set_aside(&self, checked: &Checked) {
        for set_aside in &checked.set_aside {
            app_log::write(
                LogKind::Event,
                &format!(
                    "preset file set aside: {} ({:?})",
                    set_aside.path, set_aside.why
                ),
            );
        }
    }

    /// The preset's model through the sample-rate rule: the chain's rate the user has to agree to
    /// before it is, for one of unknown rate.
    fn preset_model_rate_to_agree(&self, checked: &mut Checked) -> Option<u32> {
        let model = checked.model_to_admit()?.clone();
        let facts = crate::nam_file::inspect(Path::new(&model.path)).ok();
        checked.admit_model(facts.as_ref(), &self.consents.borrow())
    }

    /// Logs and says that the preset at `path` is not used, and why.
    fn refuse_preset(&self, path: &str, text: &str) {
        app_log::write(LogKind::Error, &format!("preset refused: {path}: {text}"));
        self.announce(Announcement::PresetRefused, text, Priority::Ordinary);
    }

    /// The preset's model through the sample-rate rule, as a model chosen for a block: of
    /// another rate it is set aside; of an unknown one the user is asked first, and it is set
    /// aside without the agreement.
    fn admit_preset_model(&self, checked: &mut Checked) {
        let Some(chain_rate) = self.preset_model_rate_to_agree(checked) else {
            return;
        };
        let Some(model) = checked.model_to_admit().cloned() else {
            return;
        };
        let question = consent_question(chain_rate);
        if self.agree_to_rate(&question, &model.path, &model.sha256, chain_rate) {
            self.preset_model_rate_to_agree(checked);
        } else {
            checked.model_not_agreed();
        }
    }

    /// Says `text` about a preset applied: a file set aside makes it a warning, said at every
    /// level.
    fn say_preset(&self, checked: &Checked, text: &str, otherwise: Announcement) {
        let announcement = if checked.set_aside.is_empty() {
            otherwise
        } else {
            Announcement::PresetSetAside
        };
        self.announce(announcement, text, Priority::Ordinary);
    }

    fn preset_refused(&self, error: &PresetError) {
        app_log::write(LogKind::Error, &format!("preset not saved: {error:?}"));
        self.announce(
            Announcement::PresetRefused,
            &error.text(),
            Priority::Ordinary,
        );
    }
}
