//! The projects around the one open (`namplivi_core::project_files`): the recent ones, in a submenu
//! of the File menu that follows them as the application runs, and the next and previous ones of
//! the folder.

use std::path::Path;

use namplivi_core::commands::Submenu;
use namplivi_core::project_files::{
    Neighbours, RecentProjects, named_opened_text, neighbours, recent_gone_text,
};
use namplivi_core::tabs::Tab;

use super::projects::Opening;
use super::*;

/// A project the command `command` could not open from the project at `open`.
pub(super) struct RefusedNeighbour {
    open: PathBuf,
    command: CommandId,
    path: PathBuf,
}

impl MainWindow {
    /// After a project is opened from `path` or saved there: the file dialogs start in its folder,
    /// and it is the first of the recent projects.
    pub(super) fn remember_project(&self, path: &Path) {
        self.refused_neighbour.take();
        {
            let mut settings = self.settings.borrow_mut();
            if let Some(dir) = path.parent() {
                namplivi_core::folders::remember(&mut settings, folders::Kind::Project, dir);
            }
            let mut recent = RecentProjects::read(&settings);
            recent.used(&std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
            recent.write_to(&mut settings);
        }
        self.recent_projects_changed();
    }

    /// Saves the settings, then has the File menu follow the recent projects they hold.
    fn recent_projects_changed(&self) {
        if let Err(error) = self.save_settings() {
            self.settings_not_saved(&error);
        }
        // Not from inside the choice of one of them: its item is still in use, and macOS ends
        // Namplivi when it is gone.
        call_after(Box::new(|| {
            crate::with_window(MainWindow::list_recent_projects);
        }));
        wake_up_idle();
    }

    /// Shows the recent projects the settings hold in the File menu.
    fn list_recent_projects(&self) {
        let labels = RecentProjects::read(&self.settings.borrow()).labels();
        self.registry.set_recent_projects(labels);
        if let Some(bar) = self.frame.get_menu_bar() {
            show_recent_projects(&bar, &self.registry);
        }
        name_recent_projects(&self.frame, &self.registry);
    }

    /// Opens the recent project at `place`, from 1, in the tab in front, as Ctrl+O would. One whose
    /// file is gone leaves the list, which is said.
    pub(super) fn open_recent(&self, place: u8) {
        if !self.accept_typed() {
            return;
        }
        let mut recent = RecentProjects::read(&self.settings.borrow());
        let Some(path) = recent.get(place.into()).map(Path::to_path_buf) else {
            return;
        };
        if is_gone(&path) {
            app_log::write(
                LogKind::Event,
                &format!("recent project {} gone: removed", path.display()),
            );
            recent.remove(&path);
            recent.write_to(&mut self.settings.borrow_mut());
            self.recent_projects_changed();
            self.announce(
                Announcement::RecentProjectGone,
                &recent_gone_text(&path),
                Priority::Ordinary,
            );
            return;
        }
        self.open_project_at(&path, self.origin(), Opening::Chosen);
    }

    /// Opens the next or previous project of the folder in the tab in front. `run` refuses it where
    /// there is none.
    pub(super) fn open_neighbour(&self, id: CommandId) {
        if !self.accept_typed() {
            return;
        }
        let found = self
            .neighbours_of(self.session.tabs().borrow().current())
            .unwrap_or_default();
        let path = match id {
            CommandId::NextProject => found.next,
            _ => found.previous,
        };
        if let Some(path) = path {
            self.open_project_at(&path, self.origin(), Opening::Neighbour(id));
        }
    }

    /// The projects around the one `tab` holds, past the one the last command refused to open;
    /// `None` when its chain comes from no file.
    pub(super) fn neighbours_of(&self, tab: &Tab<Origin>) -> Option<Neighbours> {
        let open = self.file_of(tab)?;
        let mut found = neighbours(&open);
        if let Some(refused) = self.refused_neighbour.borrow().as_ref()
            && refused.open == open
        {
            let past = neighbours(&refused.path);
            match refused.command {
                CommandId::NextProject => found.next = past.next,
                _ => found.previous = past.previous,
            }
        }
        Some(found)
    }

    fn file_of(&self, tab: &Tab<Origin>) -> Option<PathBuf> {
        match tab.kind() {
            TabKind::Local => self.document.borrow().path().map(Path::to_path_buf),
            TabKind::Remote(_) => tab.file().map(Path::to_path_buf),
        }
    }

    /// The project at `path` could not be opened: the command that went to it as a neighbour goes
    /// past it the next time, or a damaged file would keep the ones after it out of reach.
    pub(super) fn pass_over(&self, path: &Path, opening: Opening) {
        let Opening::Neighbour(command) = opening else {
            return;
        };
        let open = self.file_of(self.session.tabs().borrow().current());
        *self.refused_neighbour.borrow_mut() = open.map(|open| RefusedNeighbour {
            open,
            command,
            path: path.to_path_buf(),
        });
    }

    /// The project opened as a neighbour is named once it is heard, or at once when nothing plays.
    pub(super) fn name_opened_project(&self) {
        if self.transport.borrow().state() == State::Starting {
            return;
        }
        if let Some(path) = self.to_name.take() {
            self.announce(
                Announcement::NeighbourOpened,
                &named_opened_text(&path),
                Priority::Ordinary,
            );
        }
    }
}

/// Whether the file at `path` no longer exists, rather than being out of reach with its drive.
fn is_gone(path: &Path) -> bool {
    let missing =
        std::fs::metadata(path).is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
    missing && path.ancestors().last().is_some_and(Path::exists)
}

/// Where the recent projects' submenu is: its menu's place in the bar, then its own in that menu.
fn recent_projects_place(registry: &Registry) -> Option<[usize; 2]> {
    let menu = MenuId::ALL.iter().position(|&menu| menu == MenuId::File)?;
    let entries = registry.menu_entries(MenuId::File);
    let at = entries
        .iter()
        .position(|entry| matches!(entry, MenuEntry::Submenu(Submenu::RecentProjects, _)))?;
    Some([menu, at])
}

/// Names the recent projects for the screen readers, once `frame` has its menu bar.
pub(super) fn name_recent_projects(frame: &Frame, registry: &Registry) {
    let names: Vec<String> = registry
        .in_menu(MenuId::File)
        .filter(|command| command.submenu == Some(Submenu::RecentProjects))
        .map(|command| plain(&registry.menu_label(command.id)))
        .collect();
    if let Some(place) = recent_projects_place(registry) {
        let place = place.map(|at| i32::try_from(at).expect("a short menu"));
        platform::name_menu_items(frame.get_handle(), place, &names);
    }
}

/// Puts the recent projects `registry` names in their submenu of `bar`, greyed without any.
pub(super) fn show_recent_projects(bar: &MenuBar, registry: &Registry) {
    let Some([menu, at]) = recent_projects_place(registry) else {
        return;
    };
    let items = bar.get_menu(menu).map(|file| file.get_menu_items());
    let Some(item) = items.as_ref().and_then(|items| items.get(at)) else {
        return;
    };
    let mut entries = registry.menu_entries(MenuId::File);
    let MenuEntry::Submenu(_, commands) = entries.swap_remove(at) else {
        return;
    };
    if let Some(inner) = item.get_sub_menu() {
        for former in inner.get_menu_items() {
            inner.delete_item(&former);
        }
        for command in &commands {
            append_command(&inner, registry, command, None);
        }
    }
    item.enable(!commands.is_empty());
}
