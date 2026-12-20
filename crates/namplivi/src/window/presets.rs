//! The block presets in the window (`namplivi_core::presets`): the four commands of the Block
//! menu, the dialogs that name and choose a preset, and what each says.

use namplivi_core::block_types::addable;
use namplivi_core::presets::{self, Checked, Entry, Preset, PresetError};

use super::*;
use crate::preset_dialog;

impl MainWindow {
    /// The presets folder as the settings set it.
    pub(super) fn presets_folder(&self) -> PathBuf {
        self.user_folders().presets
    }

    /// The types of block the presets folder holds a preset of, for `Situation`.
    pub(super) fn preset_kinds(&self) -> Vec<Processor> {
        presets::kinds(&self.presets_folder())
    }

    /// "Save block as preset…": a name asked, then the selected block's sound written under it;
    /// a preset of that name and type is replaced only once the user agrees (Enter answers No: a
    /// replaced file cannot be undone), otherwise the name is asked again.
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
        let folder = self.presets_folder();
        let title = plain(&command_label(CommandId::SaveBlockPreset));
        let mut initial = block.name.clone();
        let origin = self.origin();
        let name = loop {
            let Some(name) = self.ask_text(
                &title,
                &preset_name_label_text(),
                &initial,
                presets::checked_preset_name,
            ) else {
                self.restore(origin);
                return;
            };
            if !presets::path_of(&folder, preset.processor, &name).exists() {
                break name;
            }
            let answer = self.modal(|| {
                MessageDialog::builder(&self.frame, &presets::replace_question(&name), "Namplivi")
                    .with_style(
                        MessageDialogStyle::YesNo
                            | MessageDialogStyle::NoDefault
                            | MessageDialogStyle::IconQuestion,
                    )
                    .build()
                    .show_modal()
            });
            if answer == ID_YES {
                break name;
            }
            initial = name;
        };
        match presets::save(&folder, &name, &preset) {
            Ok(path) => {
                app_log::write(LogKind::Event, &format!("preset saved: {}", path.display()));
                self.announce(
                    Announcement::PresetSaved,
                    &presets::saved_text(&name),
                    Priority::Ordinary,
                );
            }
            Err(error) => self.preset_refused(&error),
        }
        self.restore(origin);
    }

    /// "Load preset…": a preset of the selected block's type chosen, then its sound given to the
    /// block, one undo step, a text typed in one of its settings given up; the focus goes back
    /// where it was, as [`MainWindow::focus_after_choice`] says. A file it names that is missing or
    /// changed is set aside and said.
    pub(super) fn load_block_preset(&self) {
        let Some((id, processor)) = self
            .session
            .borrow()
            .selected()
            .map(|n| (n.id, n.processor))
        else {
            return;
        };
        let entries = presets::of_type(&self.presets_folder(), processor);
        let title = plain(&command_label(CommandId::LoadBlockPreset));
        let origin = self.origin();
        let mut loaded = false;
        let chosen = self.choose_preset(&entries, |parent| {
            preset_dialog::choose(parent, &title, processor, &entries)
        });
        if let Some(entry) = chosen
            && let Some(mut checked) = self.read_preset(&entry)
        {
            if checked.preset.processor != processor {
                app_log::write(
                    LogKind::Error,
                    &format!("preset of another type: {}", entry.path.display()),
                );
                self.announce(
                    Announcement::PresetRefused,
                    &presets::other_type_text(checked.preset.processor),
                    Priority::Ordinary,
                );
            } else {
                self.admit_preset_model(&mut checked);
                if !self.block_gone(id) {
                    let plan = engine::snapshot(&self.session.borrow().heard());
                    loaded = true;
                    let changed = self.session.borrow_mut().load_preset(id, &checked);
                    self.page().settings().give_up_typed();
                    self.show_chain();
                    if changed {
                        self.reload_if_changed(&plan);
                    }
                    let mut said = vec![presets::loaded_text(&entry.name)];
                    said.extend(checked.set_aside.iter().map(|s| s.text()));
                    self.say_preset(&checked, &said.join(" "), Announcement::PresetLoaded);
                }
            }
        }
        self.focus_after_choice(loaded, origin);
    }

    /// "Add from preset…": a preset of any type the engine plays chosen, after its type or "All",
    /// then an active block with its sound added where Ctrl+B adds one, named after it, one undo
    /// step. The focus goes to the chain, or back where it was if none is added.
    pub(super) fn add_from_preset(&self) {
        let playable = addable(self.features());
        let entries: Vec<Entry> = presets::list(&self.presets_folder())
            .into_iter()
            .filter(|e| playable.contains(&e.processor))
            .collect();
        let title = plain(&command_label(CommandId::AddFromPreset));
        let types = presets::type_choices(&playable);
        let origin = self.origin();
        let mut added = false;
        let chosen = self.choose_preset(&entries, |parent| {
            preset_dialog::choose_by_type(parent, &title, &types, &entries)
        });
        if let Some(entry) = chosen
            && let Some(mut checked) = self.read_preset(&entry)
        {
            self.admit_preset_model(&mut checked);
            let plan = engine::snapshot(&self.session.borrow().heard());
            let block = self.session.borrow_mut().add_preset(&entry.name, &checked);
            match block {
                Some(_) => {
                    added = true;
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
                        let said: Vec<String> =
                            checked.set_aside.iter().map(|s| s.text()).collect();
                        self.say_preset(&checked, &said.join(" "), Announcement::PresetLoaded);
                    }
                }
                None => {
                    app_log::write(
                        LogKind::Error,
                        &format!(
                            "preset without its impulse response: {}",
                            entry.path.display()
                        ),
                    );
                    self.announce(
                        Announcement::PresetRefused,
                        &presets::no_convolution_text(),
                        Priority::Ordinary,
                    );
                }
            }
        }
        self.restore(if added { Origin::Chain } else { origin });
    }

    /// "Open presets folder": the Explorer or the Finder on it, made first if it is missing.
    pub(super) fn open_presets_folder(&self) {
        let folder = self.presets_folder();
        let opened = std::fs::create_dir_all(&folder).is_ok() && platform::open_folder(&folder);
        if !opened {
            self.folder_not_opened(&folder);
        }
    }

    /// The preset chosen among `entries` in the preset dialog `ask` opens over the window, if any.
    fn choose_preset(
        &self,
        entries: &[Entry],
        ask: impl FnOnce(&Frame) -> Option<Entry>,
    ) -> Option<Entry> {
        if entries.is_empty() {
            return None;
        }
        self.modal(|| ask(&self.frame))
    }

    /// The preset of `entry`, read in full and its files checked; a preset that cannot be read
    /// is said, and gives none.
    fn read_preset(&self, entry: &Entry) -> Option<Checked> {
        match presets::load(&entry.path) {
            Ok(preset) => {
                let checked = presets::check(preset);
                for set_aside in &checked.set_aside {
                    app_log::write(
                        LogKind::Event,
                        &format!("preset file set aside: {}", set_aside.path),
                    );
                }
                Some(checked)
            }
            Err(error) => {
                app_log::write(
                    LogKind::Error,
                    &format!("preset not read: {}: {error:?}", entry.path.display()),
                );
                self.announce(
                    Announcement::PresetRefused,
                    &presets::refused_text(&error),
                    Priority::Ordinary,
                );
                None
            }
        }
    }

    /// The preset's model through the sample-rate rule, as a model chosen for a block: of
    /// another rate it is set aside; of an unknown one the user is asked first, and it is set
    /// aside without the agreement.
    fn admit_preset_model(&self, checked: &mut Checked) {
        let Some(model) = checked.model_to_admit().cloned() else {
            return;
        };
        let facts = crate::nam_file::inspect(std::path::Path::new(&model.path)).ok();
        let asked = checked.admit_model(facts.as_ref(), &self.consents.borrow());
        if let Some(chain_rate) = asked {
            if self.agree_to_rate(&model.path, &model.sha256, chain_rate) {
                checked.admit_model(facts.as_ref(), &self.consents.borrow());
            } else {
                checked.model_not_agreed();
            }
        }
        for set_aside in checked
            .set_aside
            .iter()
            .filter(|s| s.why != presets::Why::MissingOrChanged)
        {
            app_log::write(
                LogKind::Event,
                &format!(
                    "preset model set aside: {} ({:?})",
                    set_aside.path, set_aside.why
                ),
            );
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
