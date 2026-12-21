//! Options > Language: the interface speaks the language chosen at once, and the next starts
//! keep it. Every part of the window reads its texts again where it stands ([`Relabel`]), so the
//! focus, the selection and the open branches stay; only the result is said.

use namplivi_core::text;

use super::*;
use crate::relabel::{Relabel, relabel_control};

impl MainWindow {
    pub(super) fn choose_language(&self, code: &str) {
        let former = system_menu_titles(&self.registry);
        text::switch(code);
        let titles: Vec<_> = former
            .into_iter()
            .zip(system_menu_titles(&self.registry))
            .collect();
        crate::platform::retitle_system_menus(&titles);
        *self.language.borrow_mut() = code.to_string();
        app_log::write(LogKind::Event, &format!("language {code}"));
        self.relabel();
        self.settings.borrow_mut().language = Some(code.to_string());
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
            return;
        }
        self.announce(
            Announcement::LanguageChosen,
            &fill(&t("Language: {0}."), &[&language_name(code)]),
            Priority::Ordinary,
        );
    }

    /// Every translated text of the window, and of the windows it holds open, read again in the
    /// language in use.
    fn relabel(&self) {
        if let Some(bar) = self.frame.get_menu_bar() {
            relabel_menu_bar(&bar, &self.registry);
        }
        relabel_control(&self.notebook, &tabs_label_text());
        platform::name_by_its_label(&self.notebook, &tabs_label_text());
        relabel_control(&self.help_button, &command_label(CommandId::Help));
        for part in self.translated_parts() {
            part.relabel();
        }
        self.rename_tabs();
        // The settings' heading and values, which the language formats, as the pane shows them.
        self.show_chain();
    }

    /// The parts of the window that show translated text besides its own controls: a part added
    /// to the window is listed here.
    fn translated_parts(&self) -> Vec<Rc<dyn Relabel>> {
        let mut parts: Vec<Rc<dyn Relabel>> = Vec::new();
        for page in self.pages.borrow().iter() {
            parts.push(page.clone());
        }
        if let Some(journal) = self.journal_window() {
            parts.push(journal);
        }
        if let Some(view) = self.meter.borrow().as_ref() {
            parts.push(view.window.clone());
        }
        parts
    }
}

/// On a Mac, the titles of the application menu and the Window menu in the language in use, which
/// wxWidgets writes once, when the bar is made. Those of Namplivi's own commands come from the
/// registry, the others from wxWidgets' catalogue. None elsewhere.
fn system_menu_titles(registry: &Registry) -> Vec<String> {
    if registry.platform() != Platform::Mac {
        return Vec::new();
    }
    let translations = Translations::get();
    let of_wx = |context: &str, english: &str| {
        translations
            .as_ref()
            .and_then(|all| all.get_string(&format!("{context}\u{4}{english}"), ""))
            .unwrap_or_else(|| english.to_string())
    };
    let name = wxdragon::app::get_app_instance()
        .map_or_else(String::new, |app| app.get_app_display_name());
    let mut titles: Vec<String> = [CommandId::About, CommandId::AudioSettings]
        .map(|command| text::plain(&registry.menu_label(command)))
        .into();
    titles.extend(
        [
            "Services",
            "Hide %s",
            "Hide Others",
            "Show All",
            "Quit %s",
            "Minimize",
            "Zoom",
            "Bring All to Front",
        ]
        .map(|english| of_wx("macOS menu item", english).replace("%s", &name)),
    );
    titles.push(of_wx("macOS menu name", "Window"));
    titles
}

/// The menu bar's titles, items and helps, as [`menu_bar`] wrote them, in the language in use. The
/// ticks and what is greyed stay; wxWidgets writes each accelerator again with its own key names.
fn relabel_menu_bar(bar: &MenuBar, registry: &Registry) {
    for (at, menu) in MenuId::ALL.into_iter().enumerate() {
        bar.set_menu_label(at, &menu_title(menu));
        let Some(built) = bar.get_menu(at) else {
            continue;
        };
        let items = built.get_menu_items();
        for (item, entry) in items.iter().zip(registry.menu_entries(menu)) {
            match entry {
                MenuEntry::Command(command) => relabel_item(&built, item, registry, command),
                MenuEntry::Submenu(submenu, commands) => {
                    item.set_label(&submenu_title(submenu));
                    if let Some(inner) = item.get_sub_menu() {
                        for (item, command) in inner.get_menu_items().iter().zip(commands) {
                            relabel_item(&inner, item, registry, command);
                        }
                    }
                }
                MenuEntry::Separator => {}
            }
        }
    }
}

/// The menu bar's keys known by their place, named as the layout in use names them now: it may have
/// changed since the bar was made.
pub(super) fn name_placed_keys(bar: &MenuBar, registry: &Registry) {
    let placed = registry.listed().filter(|c| c.menu.is_some());
    for command in placed.filter(|c| c.chord.is_some_and(is_placed)) {
        let Some(item) = bar.find_item(menu_id(registry, command.id)) else {
            continue;
        };
        let text = menu_text(&registry.menu_label(command.id), command);
        if item.get_label() != text {
            item.set_label(&text);
        }
    }
}

/// The accelerator after a relabelled item's tab: on Windows the chord as the interface writes it,
/// which wxWidgets reads in the language in use; on a Mac in English, which wxWidgets turns into
/// the system's own symbols.
fn relabelled_accelerator(registry: &Registry, chord: Chord) -> String {
    match registry.platform() {
        Platform::Windows => chord.written(Platform::Windows),
        Platform::Mac => chord.accelerator(),
    }
}

/// wxWidgets writes an item's accelerator with its own key names only as it inserts the item: a
/// label set later is shown as given. It reads that accelerator in English or in the language in
/// use, so the chord is given as the interface writes it, which is wxWidgets' own form.
fn relabel_item(menu: &Menu, item: &MenuItem, registry: &Registry, command: &Command) {
    let label = registry.menu_label(command.id);
    item.set_label(&match command.chord {
        Some(chord) if is_placed(chord) => placed_menu_text(&label, chord),
        Some(chord) => format!("{label}\t{}", relabelled_accelerator(registry, chord)),
        None => label,
    });
    menu.set_help_string(
        menu_id(registry, command.id),
        &command_help(command.id, crate::platform::current()),
    );
}
