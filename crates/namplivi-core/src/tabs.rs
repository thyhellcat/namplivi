//! The tabs of the window. The local tab, the standalone application with its project and its
//! device, is always there, first, and never closes. A remote tab edits one instance of the
//! plugin, which it names by a stable identifier. Each tab has its own session (chain, history,
//! selection) and remembers where the focus was in it, so that coming back puts it there again.
//!
//! `F` is where the focus was, as the window knows its controls.

use std::path::{Path, PathBuf};

use crate::chain::{Chain, same_name};
use crate::commands::CommandId;
use crate::levels::Levels;
use crate::output_level::OutputLevel;
use crate::parameters::HeardIn;
use crate::project::{self, Project, ProjectError};
use crate::session::Session;
use crate::text::{fill, t};

/// The most tabs Ctrl+1 to Ctrl+9 reach.
pub const NUMBERED_TABS: usize = 9;

/// The stable identifier of one instance of the plugin: it survives saves of the host's session,
/// and one instance never has two tabs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstanceId(pub String);

impl InstanceId {
    /// An identifier no instance holds yet, a GUID as the plugin makes its own.
    pub fn fresh() -> InstanceId {
        InstanceId(crate::chain::NodeId::new().to_string())
    }
}

/// Where an instance that links goes ([`Tabs::link`]): the tab at `index`, which names the
/// instance by `instance`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    pub index: usize,
    pub instance: InstanceId,
    /// Whether the tab is new; otherwise it is the instance's own, its chain replaced.
    pub opened: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabKind {
    Local,
    Remote(InstanceId),
}

impl TabKind {
    /// Where the tab's chain is heard.
    fn place(&self) -> HeardIn {
        match self {
            TabKind::Local => HeardIn::Application,
            TabKind::Remote(_) => HeardIn::Plugin,
        }
    }
}

#[derive(Debug)]
pub struct Tab<F> {
    kind: TabKind,
    name: String,
    session: Session,
    /// How far its output went over the ceiling.
    output: OutputLevel,
    /// Where the focus was when the tab was left; `None` until it is left once.
    focus: Option<F>,
    /// A remote tab's copy: the file Ctrl+S writes without asking, once it has written it.
    copy: Option<PathBuf>,
    /// The file a remote tab's chain was opened from, which the next Ctrl+S proposes.
    opened: Option<PathBuf>,
}

/// Where Ctrl+S writes a remote tab's copy of its instance's chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CopyTarget {
    /// The file written before, rewritten without a question.
    Write(PathBuf),
    /// The user is asked where, `proposed` offered first.
    Ask { proposed: Option<PathBuf> },
}

impl<F> Tab<F> {
    fn new(kind: TabKind, name: &str, session: Session) -> Self {
        let place = kind.place();
        Tab {
            kind,
            name: name.to_string(),
            session: session.heard_in(place),
            output: OutputLevel::default(),
            focus: None,
            copy: None,
            opened: None,
        }
    }

    pub fn kind(&self) -> &TabKind {
        &self.kind
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    /// How far its output is over the ceiling, at its general volume: negative under it, `None` when
    /// nothing was heard of its chain ([`OutputLevel::over`]).
    pub fn output_over(&self) -> Option<f64> {
        self.output.over(&self.session)
    }

    /// How far its output clips; `None` when it does not ([`OutputLevel::overshoot`]).
    pub fn overshoot(&self) -> Option<f64> {
        self.output.overshoot(&self.session)
    }

    /// The tab's chain may have changed ([`OutputLevel::follow`]).
    pub fn follow_output(&mut self) {
        self.output.follow(&self.session);
    }

    /// One reading of the tab's engine ([`OutputLevel::read`]).
    pub fn read_output(&mut self, levels: &Levels, given: bool, cut: bool) {
        self.output.read(&self.session, levels, given, cut);
    }

    /// An output level that hears only what the tab plays from here on ([`OutputLevel::from_here`]).
    pub fn output_from_here(&self) -> OutputLevel {
        self.output.from_here()
    }

    /// The user was told what `heard` holds ([`OutputLevel::checked`]).
    pub fn output_checked(&mut self, heard: &OutputLevel) {
        self.output.checked(heard, &self.session);
    }

    /// The general volume that ends the clipping of its output ([`OutputLevel::correction`]).
    pub fn output_correction(&self) -> Option<f64> {
        self.output.correction(&self.session)
    }

    /// The overshoot of its output to announce now, if any ([`OutputLevel::to_announce`]).
    pub fn overshoot_to_announce(&mut self) -> Option<f64> {
        self.output.to_announce(&self.session)
    }

    /// The last one was never said ([`OutputLevel::not_announced`]).
    pub fn overshoot_not_announced(&mut self) {
        self.output.not_announced();
    }

    /// That volume was set ([`OutputLevel::corrected`]).
    pub fn output_corrected(&mut self) {
        self.output.corrected();
    }

    /// Ctrl+S in a remote tab, or Ctrl+Shift+S with `choose`: the first copy asks where, proposing
    /// the file the chain was opened from in this tab; the next ones rewrite the same file.
    pub fn copy_target(&self, choose: bool) -> CopyTarget {
        match (&self.copy, choose) {
            (Some(path), false) => CopyTarget::Write(path.clone()),
            (copy, _) => CopyTarget::Ask {
                proposed: self.opened.clone().or_else(|| copy.clone()),
            },
        }
    }

    /// The project file a remote tab's chain was opened from or copied to, the later of the two.
    pub fn file(&self) -> Option<&Path> {
        self.opened.as_deref().or(self.copy.as_deref())
    }

    /// Writes a copy of the tab's chain to `path` as a project, with its files; `elsewhere` and what
    /// is returned are those of [`project::save`]. Ctrl+S rewrites that file from then on.
    pub fn save_copy(
        &mut self,
        path: &Path,
        elsewhere: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Vec<String>, ProjectError> {
        let copy = Project {
            chain: self.session.chain().clone(),
        };
        let missing = project::save(path, &copy, elsewhere)?;
        self.copy = Some(path.to_path_buf());
        self.opened = None;
        Ok(missing)
    }

    /// Replaces the tab's chain by `project`, opened from `path`, as one undo step. The next Ctrl+S
    /// proposes that file.
    pub fn open_copy(&mut self, path: &Path, project: Project) {
        self.session.replace(project.chain);
        self.copy = None;
        self.opened = Some(path.to_path_buf());
    }

    /// Empties the tab's chain as one undo step, and forgets the files its copy went to or came
    /// from: the next Ctrl+S asks where. An empty chain stays as it is, with no step.
    pub fn new_chain(&mut self) {
        if !self.session.chain().is_empty() {
            self.session.replace(Chain::empty());
        }
        self.copy = None;
        self.opened = None;
    }
}

/// Why a command of the local audio is refused in a remote tab, unless the emergency mute holds the
/// instance: the DAW holds that instance's sound. `None` for any other command.
pub fn remote_refusal(id: CommandId) -> Option<String> {
    held_by_the_daw(id).then(remote_refusal_text)
}

/// Whether `id` is a command of the local audio, which a remote tab refuses unless the emergency mute
/// holds its instance.
pub fn held_by_the_daw(id: CommandId) -> bool {
    id == CommandId::AudioToggle
}

/// What a command of the local audio says in a remote tab.
pub fn remote_refusal_text() -> String {
    t("In a track's tab, your music software starts and stops the sound.")
}

/// What the application says when a project opened in a remote tab replaced its instance's chain.
pub fn remote_opened_text() -> String {
    t("Chain opened in the plugin.")
}

/// What the application says when an instance disappears and its tab closes.
pub fn instance_closed_text(name: &str) -> String {
    fill(&t("Plugin closed: {0}."), &[name])
}

/// A change of tab: the tab left, the tab now current, and where the focus goes in it, `None`
/// for the window's first control. Leaving a tab for itself moves nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switched<F> {
    pub from: usize,
    pub to: usize,
    pub focus: Option<F>,
}

impl<F> Switched<F> {
    pub fn moved(&self) -> bool {
        self.from != self.to
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabError {
    /// Ctrl+digit beyond the tabs open: the number asked for, from 1.
    NoSuchTab(usize),
    /// The local tab does not close.
    LocalTab,
}

impl TabError {
    /// What the application says of the refusal.
    pub fn text(&self) -> String {
        match self {
            TabError::NoSuchTab(number) => fill(&t("There is no tab {0}."), &[&number.to_string()]),
            TabError::LocalTab => t("The local tab does not close."),
        }
    }
}

/// A tab closed, and the change of tab that followed.
#[derive(Debug)]
pub struct Closed<F> {
    pub tab: Tab<F>,
    pub switched: Switched<F>,
    /// The tab closed was the one in front: another is shown, even when it takes the same place.
    pub was_current: bool,
}

#[derive(Debug)]
pub struct Tabs<F> {
    tabs: Vec<Tab<F>>,
    current: usize,
}

impl<F: Clone> Tabs<F> {
    /// The local tab alone, named `name`, on `session`.
    pub fn new(name: &str, session: Session) -> Self {
        Tabs {
            tabs: vec![Tab::new(TabKind::Local, name, session)],
            current: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// Never: the local tab is always there.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn current_index(&self) -> usize {
        self.current
    }

    pub fn current(&self) -> &Tab<F> {
        &self.tabs[self.current]
    }

    pub fn current_mut(&mut self) -> &mut Tab<F> {
        &mut self.tabs[self.current]
    }

    pub fn get(&self, index: usize) -> Option<&Tab<F>> {
        self.tabs.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut Tab<F>> {
        self.tabs.get_mut(index)
    }

    pub fn tabs(&self) -> impl Iterator<Item = &Tab<F>> {
        self.tabs.iter()
    }

    /// The local tab: always the first.
    pub fn local(&self) -> &Tab<F> {
        &self.tabs[0]
    }

    /// The local tab: always the first.
    pub fn local_mut(&mut self) -> &mut Tab<F> {
        &mut self.tabs[0]
    }

    /// Every chain gives another sound, for a reason none of them tells: the machine's sound settings
    /// ([`OutputLevel::changed`]).
    pub fn outputs_changed(&mut self) {
        for tab in &mut self.tabs {
            tab.output.changed();
        }
    }

    pub fn rename(&mut self, index: usize, name: &str) {
        if let Some(tab) = self.tabs.get_mut(index) {
            tab.name = name.to_string();
        }
    }

    /// Adds a remote tab for `instance` after the others, without going to it: its index. An
    /// instance that has a tab already keeps it, and no second one opens.
    pub fn open_remote(&mut self, instance: InstanceId, name: &str, session: Session) -> usize {
        if let Some(index) = self.find_remote(&instance) {
            return index;
        }
        self.tabs
            .push(Tab::new(TabKind::Remote(instance), name, session));
        self.tabs.len() - 1
    }

    /// An instance links with the identifier `instance`, its chain in `session`. `live`: another
    /// instance linked now holds that identifier, so this one is a copy of it (a duplicated track
    /// or plugin, a session opened twice): it gets a fresh identifier and a tab of its own, named
    /// `name`. Otherwise an instance that has a tab is the same one linking again, its previous
    /// link closed: its tab keeps its name and takes `session`, the version the host restored,
    /// with a history of its own, so that no undo brings back a chain the instance no longer has.
    /// An instance without a tab gets one named `name`. Nothing changes the tab in front.
    pub fn link(
        &mut self,
        instance: InstanceId,
        live: bool,
        name: &str,
        session: Session,
    ) -> Linked {
        let instance = if live { InstanceId::fresh() } else { instance };
        if let Some(index) = self.find_remote(&instance) {
            let tab = &mut self.tabs[index];
            let mut session = session;
            session.set_clipboard(tab.session.take_clipboard());
            tab.session = session.heard_in(tab.kind.place());
            return Linked {
                index,
                instance,
                opened: false,
            };
        }
        self.tabs
            .push(Tab::new(TabKind::Remote(instance.clone()), name, session));
        Linked {
            index: self.tabs.len() - 1,
            instance,
            opened: true,
        }
    }

    /// The name a remote tab takes, as [`remote_name`] makes it, never the name of another tab:
    /// "Instance <n>" takes the first number free, and a track's name taken already gets the first
    /// number free after it, " (2)", " (3)"... `except` is the tab being renamed, whose own name
    /// counts as free.
    pub fn remote_tab_name(
        &self,
        track: Option<&str>,
        host: Option<&str>,
        except: Option<usize>,
    ) -> String {
        let taken = |name: &str| {
            self.tabs
                .iter()
                .enumerate()
                .any(|(i, tab)| Some(i) != except && same_name(&tab.name, name))
        };
        if track.is_none() {
            return (1..)
                .map(|n| remote_name(None, host, n))
                .find(|name| !taken(name))
                .expect("a free number exists");
        }
        let desired = remote_name(track, host, 0);
        if !taken(&desired) {
            return desired;
        }
        (2..)
            .map(|n| format!("{desired} ({n})"))
            .find(|name| !taken(name))
            .expect("a free number exists")
    }

    /// The tab of `instance`, if it has one.
    pub fn find_remote(&self, instance: &InstanceId) -> Option<usize> {
        self.tabs
            .iter()
            .position(|tab| tab.kind == TabKind::Remote(instance.clone()))
    }

    /// Goes to the tab at `index`, from 0, as Ctrl+digit would. `None` beyond the tabs.
    pub fn show(&mut self, index: usize, focus: Option<F>) -> Option<Switched<F>> {
        (index < self.tabs.len()).then(|| self.switch(index, focus))
    }

    /// Ctrl+Tab: the next tab, the first after the last. `focus` is where the focus is now.
    pub fn next(&mut self, focus: Option<F>) -> Switched<F> {
        let to = (self.current + 1) % self.tabs.len();
        self.switch(to, focus)
    }

    /// Ctrl+Shift+Tab: the previous tab, the last before the first.
    pub fn previous(&mut self, focus: Option<F>) -> Switched<F> {
        let to = (self.current + self.tabs.len() - 1) % self.tabs.len();
        self.switch(to, focus)
    }

    /// Ctrl+`number`: the tab at that place, from 1. A number beyond the tabs changes nothing.
    pub fn go_to(&mut self, number: usize, focus: Option<F>) -> Result<Switched<F>, TabError> {
        let to = self.index_of(number)?;
        Ok(self.switch(to, focus))
    }

    /// The index of the tab at place `number`, from 1.
    fn index_of(&self, number: usize) -> Result<usize, TabError> {
        number
            .checked_sub(1)
            .filter(|&i| i < self.tabs.len())
            .ok_or(TabError::NoSuchTab(number))
    }

    /// Whether the tab command `id` takes the tab in front away: one that designates it changes
    /// nothing.
    pub fn leaves_the_current(&self, id: CommandId) -> bool {
        match id {
            CommandId::NextTab | CommandId::PreviousTab => self.tabs.len() > 1,
            CommandId::GoToTab(number) => self
                .index_of(usize::from(number))
                .is_ok_and(|index| index != self.current),
            CommandId::CloseTab => self.current != 0,
            _ => false,
        }
    }

    /// Why the tab command `id` cannot act on these tabs now; `None` for one that can, and for
    /// any other command.
    pub fn refusal(&self, id: CommandId) -> Option<TabError> {
        match id {
            CommandId::GoToTab(number) => self.index_of(usize::from(number)).err(),
            CommandId::CloseTab => (self.current == 0).then_some(TabError::LocalTab),
            _ => None,
        }
    }

    /// Ctrl+F4: closes the current tab, refused on the local tab. The focus goes to the next tab,
    /// otherwise the previous one, as after a deletion.
    pub fn close_current(&mut self) -> Result<Closed<F>, TabError> {
        if let Some(error) = self.refusal(CommandId::CloseTab) {
            return Err(error);
        }
        self.close(self.current)
    }

    /// The tab of an instance that disappeared closes, as [`Tabs::close`] closes it. `None` when
    /// the instance has no tab.
    pub fn close_instance(&mut self, instance: &InstanceId) -> Option<Closed<F>> {
        let index = self.find_remote(instance)?;
        self.close(index).ok()
    }

    /// Closes the tab at `index`, refused on the local tab. Closing another tab than the current
    /// one keeps the current tab and its focus.
    pub fn close(&mut self, index: usize) -> Result<Closed<F>, TabError> {
        if index == 0 {
            return Err(TabError::LocalTab);
        }
        if index >= self.tabs.len() {
            return Err(TabError::NoSuchTab(index + 1));
        }
        let was_current = index == self.current;
        let mut tab = self.tabs.remove(index);
        if was_current {
            let clipboard = tab.session.take_clipboard();
            let to = index.min(self.tabs.len() - 1);
            self.tabs[to].session.set_clipboard(clipboard);
        }
        let switched = if was_current {
            self.current = index.min(self.tabs.len() - 1);
            Switched {
                from: index,
                to: self.current,
                focus: self.current().focus.clone(),
            }
        } else {
            if index < self.current {
                self.current -= 1;
            }
            Switched {
                from: self.current,
                to: self.current,
                focus: None,
            }
        };
        Ok(Closed {
            tab,
            switched,
            was_current,
        })
    }

    fn switch(&mut self, to: usize, focus: Option<F>) -> Switched<F> {
        let from = self.current;
        if to == from {
            return Switched {
                from,
                to,
                focus: None,
            };
        }
        self.tabs[from].focus = focus;
        let clipboard = self.tabs[from].session.take_clipboard();
        self.tabs[to].session.set_clipboard(clipboard);
        self.current = to;
        Switched {
            from,
            to,
            focus: self.tabs[to].focus.clone(),
        }
    }
}

/// The local tab's name: "Local" before the project is saved or opened, then the project's file
/// name without its extension followed by "(local)", which tells it from a track of the same name.
pub fn project_name(path: Option<&Path>) -> String {
    path.and_then(Path::file_stem)
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .map_or_else(|| t("Local"), |stem| fill(&t("{0} (local)"), &[&stem]))
}

/// The main window's title: the name of the tab in front, then the application's, as Windows
/// titles a window after its document.
pub fn window_title(tab: &str) -> String {
    format!("{tab} - Namplivi")
}

/// A remote tab's name: the host's name for the track, with the host's own name if it gives it;
/// "Instance <number>" when it names no track.
pub fn remote_name(track: Option<&str>, host: Option<&str>, number: usize) -> String {
    match (track, host) {
        (Some(track), Some(host)) => fill(&t("{0} ({1})"), &[track, host]),
        (Some(track), None) => track.to_string(),
        (None, _) => fill(&t("Instance {0}"), &[&number.to_string()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{Chain, Node, Processor};
    use crate::parameters;
    use crate::plan::plan_json;
    use crate::presets::{self, Preset};
    use crate::session::ParameterAddress;
    use crate::state_package::{self, InputMode};
    use crate::text::with_locale;

    /// Where the focus was, as a window would say it.
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Focus {
        Chain,
        Setting(&'static str),
    }

    fn instance(id: &str) -> InstanceId {
        InstanceId(id.to_string())
    }

    /// The local tab "Song" and two remote tabs, "Rhythm" and "Lead", the local one current.
    fn three_tabs() -> Tabs<Focus> {
        let mut tabs = Tabs::new("Song", Session::new(Chain::empty()));
        tabs.open_remote(instance("a"), "Rhythm", Session::new(Chain::empty()));
        tabs.open_remote(instance("b"), "Lead", Session::new(Chain::empty()));
        tabs
    }

    fn names(tabs: &Tabs<Focus>) -> Vec<&str> {
        tabs.tabs().map(Tab::name).collect()
    }

    #[test]
    fn the_window_opens_on_the_local_tab_alone() {
        let tabs: Tabs<Focus> = Tabs::new("Song", Session::new(Chain::empty()));
        assert_eq!(names(&tabs), ["Song"]);
        assert_eq!(tabs.current_index(), 0);
        assert_eq!(tabs.current().kind(), &TabKind::Local);
    }

    #[test]
    fn a_remote_tab_opens_after_the_others_without_being_gone_to() {
        let tabs = three_tabs();
        assert_eq!(names(&tabs), ["Song", "Rhythm", "Lead"]);
        assert_eq!(tabs.current_index(), 0);
        assert_eq!(
            tabs.get(2).map(Tab::kind),
            Some(&TabKind::Remote(instance("b")))
        );
    }

    #[test]
    fn next_and_previous_go_round_the_tabs() {
        let mut tabs = three_tabs();
        let order: Vec<usize> = (0..4).map(|_| tabs.next(None).to).collect();
        assert_eq!(order, [1, 2, 0, 1]);
        let order: Vec<usize> = (0..3).map(|_| tabs.previous(None).to).collect();
        assert_eq!(order, [0, 2, 1]);
    }

    #[test]
    fn next_with_the_local_tab_alone_stays_on_it_and_moves_no_focus() {
        let mut tabs = Tabs::new("Song", Session::new(Chain::empty()));
        let switched = tabs.next(Some(Focus::Setting("gain")));
        assert_eq!(
            switched,
            Switched {
                from: 0,
                to: 0,
                focus: None
            }
        );
        assert!(!switched.moved());
        assert_eq!(tabs.previous(Some(Focus::Chain)).to, 0);
    }

    #[test]
    fn a_tab_command_leaves_the_current_tab_unless_it_designates_it_or_is_refused() {
        let mut tabs = three_tabs();
        tabs.go_to(2, None).unwrap();
        let leaves = |tabs: &Tabs<Focus>, ids: &[CommandId]| {
            ids.iter()
                .map(|id| tabs.leaves_the_current(*id))
                .collect::<Vec<_>>()
        };
        let asked = [
            CommandId::NextTab,
            CommandId::PreviousTab,
            CommandId::GoToTab(1),
            CommandId::GoToTab(2),
            CommandId::GoToTab(4),
            CommandId::CloseTab,
            CommandId::Undo,
        ];
        assert_eq!(
            leaves(&tabs, &asked),
            [true, true, true, false, false, true, false]
        );
        let alone = Tabs::new("Song", Session::new(Chain::empty()));
        assert_eq!(leaves(&alone, &asked), [false; 7]);
    }

    #[test]
    fn ctrl_digit_goes_to_its_tab_and_beyond_the_tabs_changes_nothing() {
        let mut tabs = three_tabs();
        assert_eq!(tabs.go_to(3, None).map(|s| s.to), Ok(2));
        assert_eq!(tabs.go_to(4, None), Err(TabError::NoSuchTab(4)));
        assert_eq!(tabs.go_to(9, None), Err(TabError::NoSuchTab(9)));
        assert_eq!(tabs.current_index(), 2);
        assert_eq!(tabs.go_to(1, None).map(|s| s.to), Ok(0));
    }

    #[test]
    fn coming_back_to_a_tab_gives_the_focus_left_there() {
        let mut tabs = three_tabs();
        // First visit of "Rhythm": no focus of its own yet.
        assert_eq!(tabs.next(Some(Focus::Setting("gain"))).focus, None);
        // Back to "Song": the setting it was left on.
        let back = tabs.go_to(1, Some(Focus::Chain)).unwrap();
        assert_eq!(back.focus, Some(Focus::Setting("gain")));
        // And "Rhythm" kept its own.
        assert_eq!(tabs.next(None).focus, Some(Focus::Chain));
    }

    #[test]
    fn each_tab_has_its_own_chain_history_and_selection() {
        let mut tabs = three_tabs();
        tabs.current_mut().session_mut().add("Amp").unwrap();
        tabs.next(None);
        tabs.current_mut().session_mut().add("Drive").unwrap();
        tabs.current_mut().session_mut().add("Reverb").unwrap();
        let rhythm = tabs.current().session();
        assert_eq!(rhythm.selected().map(|n| n.name.as_str()), Some("Reverb"));

        // Undo in "Rhythm" takes back its last block only.
        assert!(tabs.current_mut().session_mut().undo());
        tabs.previous(None);
        let song = tabs.current_mut().session_mut();
        assert_eq!(song.chain().roots().len(), 1);
        assert_eq!(song.selected().map(|n| n.name.as_str()), Some("Amp"));
        assert!(song.undo());
        assert!(!song.undo(), "Song's history holds its own block only");
        tabs.next(None);
        assert_eq!(tabs.current().session().chain().roots().len(), 1);
        tabs.next(None);
        assert!(
            !tabs
                .current()
                .session()
                .available(crate::commands::CommandId::Undo)
        );
    }

    #[test]
    fn the_local_tab_does_not_close() {
        let mut tabs = three_tabs();
        assert_eq!(tabs.close_current().err(), Some(TabError::LocalTab));
        assert_eq!(tabs.close(0).err(), Some(TabError::LocalTab));
        assert_eq!(names(&tabs), ["Song", "Rhythm", "Lead"]);
        assert_eq!(tabs.current_index(), 0);
    }

    #[test]
    fn closing_a_tab_goes_to_the_next_otherwise_the_previous_with_its_focus() {
        let mut tabs = three_tabs();
        tabs.next(Some(Focus::Setting("gain")));
        tabs.next(None);
        tabs.go_to(2, Some(Focus::Chain)).unwrap();
        // "Rhythm" closes: "Lead", next, takes its place, with the focus left there.
        let closed = tabs.close_current().unwrap();
        assert_eq!(closed.tab.name(), "Rhythm");
        assert!(closed.was_current, "another tab is shown in the same place");
        assert_eq!(
            closed.switched,
            Switched {
                from: 1,
                to: 1,
                focus: Some(Focus::Chain)
            }
        );
        assert_eq!(names(&tabs), ["Song", "Lead"]);
        // "Lead", the last, closes: "Song", previous, with its own focus.
        let closed = tabs.close_current().unwrap();
        assert_eq!(closed.switched.to, 0);
        assert_eq!(closed.switched.focus, Some(Focus::Setting("gain")));
        assert_eq!(names(&tabs), ["Song"]);
    }

    #[test]
    fn closing_another_tab_keeps_the_current_one() {
        let mut tabs = three_tabs();
        tabs.go_to(3, None).unwrap();
        let closed = tabs.close(1).unwrap();
        assert_eq!(closed.tab.name(), "Rhythm");
        assert!(!closed.switched.moved());
        assert!(!closed.was_current);
        assert_eq!(tabs.current().name(), "Lead");
        assert_eq!(tabs.current_index(), 1);
    }

    #[test]
    fn the_local_tab_is_named_local_with_the_project_s_name_before_it() {
        let (english, untitled) = with_locale("en", || {
            (
                project_name(Some(&Path::new("songs").join("Clean tone.namplivi"))),
                project_name(None),
            )
        });
        assert_eq!(english, "Clean tone (local)");
        assert_eq!(untitled, "Local");
        let (local, named) = with_locale("fr", || {
            (
                project_name(None),
                project_name(Some(&Path::new("songs").join("test1.namplivi"))),
            )
        });
        assert_eq!(local, "Local");
        assert_eq!(named, "test1 (local)");
        let mut tabs: Tabs<Focus> = Tabs::new(&local, Session::new(Chain::empty()));
        tabs.rename(0, &named);
        assert_eq!(names(&tabs), ["test1 (local)"]);
    }

    #[test]
    fn the_window_s_title_is_the_tab_s_name_then_the_application_s() {
        assert_eq!(window_title("test1 (local)"), "test1 (local) - Namplivi");
        assert_eq!(
            window_title("Guitare rythmique"),
            "Guitare rythmique - Namplivi"
        );
    }

    /// An empty folder of the test's own.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("namplivi-tabs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn roots(tab: &Tab<Focus>) -> Vec<String> {
        tab.session()
            .chain()
            .roots()
            .iter()
            .map(|n| n.name.clone())
            .collect()
    }

    #[test]
    fn ctrl_s_in_a_remote_tab_asks_where_the_first_time_then_rewrites_the_same_file() {
        let dir = scratch("copy");
        let mut tabs = three_tabs();
        tabs.next(None);
        let tab = tabs.current_mut();
        tab.session_mut().add("Amp").unwrap();
        assert_eq!(tab.copy_target(false), CopyTarget::Ask { proposed: None });

        let path = dir.join("Rhythm.namplivi");
        tab.save_copy(&path, &|_| None).unwrap();
        let written = project::load(&path).unwrap();
        assert_eq!(&written.chain, tab.session().chain(), "a copy of the chain");

        // Then no question: the same file, rewritten with the chain as it is now.
        tab.session_mut().add("Cab").unwrap();
        assert_eq!(tab.copy_target(false), CopyTarget::Write(path.clone()));
        tab.save_copy(&path, &|_| None).unwrap();
        assert_eq!(&project::load(&path).unwrap().chain, tab.session().chain());
        // Save as asks again, offering that file.
        assert_eq!(
            tab.copy_target(true),
            CopyTarget::Ask {
                proposed: Some(path.clone())
            }
        );
        // The local tab and the other remote tab write nothing of their own yet.
        assert_eq!(
            tabs.local().copy_target(false),
            CopyTarget::Ask { proposed: None }
        );
        assert_eq!(
            tabs.get(2).unwrap().copy_target(false),
            CopyTarget::Ask { proposed: None }
        );
    }

    #[test]
    fn opening_a_project_in_a_remote_tab_replaces_its_chain_in_one_undo_step() {
        let dir = scratch("open");
        let mut tabs = three_tabs();
        tabs.local_mut().session_mut().add("Clean").unwrap();
        let path = dir.join("Clean.namplivi");
        tabs.local_mut().save_copy(&path, &|_| None).unwrap();
        tabs.next(None);
        let tab = tabs.current_mut();
        tab.session_mut().add("Drive").unwrap();
        tab.session_mut().add("Fuzz").unwrap();

        tab.open_copy(&path, project::load(&path).unwrap());
        assert_eq!(roots(tab), ["Clean"]);
        assert_eq!(
            with_locale("fr", remote_opened_text),
            "Chaîne ouverte dans le plugin."
        );
        assert_eq!(
            tab.session().selected().map(|n| n.name.as_str()),
            Some("Clean")
        );
        // The file opened is the one the next Ctrl+S proposes.
        assert_eq!(
            tab.copy_target(false),
            CopyTarget::Ask {
                proposed: Some(path.clone())
            }
        );

        // One undo gives back the instance's chain and its selection; one more takes back "Fuzz".
        assert!(tab.session_mut().undo());
        assert_eq!(roots(tab), ["Drive", "Fuzz"]);
        assert_eq!(
            tab.session().selected().map(|n| n.name.as_str()),
            Some("Fuzz")
        );
        assert!(tab.session_mut().redo());
        assert_eq!(roots(tab), ["Clean"]);
    }

    #[test]
    fn a_block_copied_in_a_remote_tab_pastes_after_another_chain_is_opened_or_made_there() {
        let path = Path::new("Clean.namplivi");
        let clean = Chain::new(vec![Node::block("Clean")]).unwrap();
        for opened in [&["Clean"][..], &[]] {
            let mut tabs = three_tabs();
            tabs.next(None);
            let tab = tabs.current_mut();
            tab.session_mut().add("Drive").unwrap();
            let drive = tab.session().selection();
            assert!(tab.session_mut().copy());

            if opened.is_empty() {
                tab.new_chain();
            } else {
                let chain = clean.clone();
                tab.open_copy(path, Project { chain });
            }
            assert_eq!(roots(tab), opened);
            assert!(tab.session_mut().paste());
            assert_eq!(roots(tab), [opened, &["Drive"]].concat());
            assert_ne!(tab.session().selection(), drive, "a new identifier");
            assert!(tab.session_mut().undo());
            assert_eq!(roots(tab), opened, "one step takes the copy back");
        }
    }

    #[test]
    fn f5_is_refused_in_a_remote_tab_as_the_daw_holds_the_sound() {
        with_locale("fr", || {
            assert_eq!(
                remote_refusal(CommandId::AudioToggle).as_deref(),
                Some(
                    "Dans l’onglet d’une piste, c’est votre logiciel de musique qui démarre et arrête le son."
                )
            );
        });
        for id in [
            CommandId::AudioSettings,
            CommandId::EmergencyMute,
            CommandId::SaveProject,
            CommandId::Undo,
        ] {
            assert_eq!(remote_refusal(id), None, "{id:?}");
        }
    }

    #[test]
    fn a_remote_tab_holds_nothing_that_closing_protects() {
        let mut tabs = three_tabs();
        let document = project::Document::default();
        let local = |tabs: &Tabs<Focus>| Project {
            chain: tabs.local().session().chain().clone(),
        };
        tabs.next(None);
        tabs.current_mut().session_mut().add("Drive").unwrap();
        assert!(
            !document.is_modified(&local(&tabs)),
            "the chain lives in the plugin"
        );
        // Closing the remote tab asks nothing either: it simply goes.
        assert!(tabs.close_current().is_ok());
        tabs.local_mut().session_mut().add("Amp").unwrap();
        assert!(document.is_modified(&local(&tabs)));
    }

    #[test]
    fn the_tab_of_an_instance_that_disappears_closes_and_is_said_by_name() {
        let mut tabs = three_tabs();
        tabs.next(Some(Focus::Setting("gain")));
        // "Lead" disappears while "Rhythm" is in front: "Rhythm" stays, with its focus.
        let closed = tabs.close_instance(&instance("b")).unwrap();
        assert_eq!(closed.tab.name(), "Lead");
        assert!(!closed.switched.moved());
        assert_eq!(names(&tabs), ["Song", "Rhythm"]);
        assert_eq!(tabs.current().name(), "Rhythm");
        // "Rhythm" disappears in front: the focus goes back to "Song" where it was left.
        let closed = tabs.close_instance(&instance("a")).unwrap();
        assert_eq!(closed.switched.to, 0);
        assert_eq!(closed.switched.focus, Some(Focus::Setting("gain")));
        assert_eq!(names(&tabs), ["Song"]);
        // An instance without a tab, its tab already closed by Ctrl+F4, closes nothing.
        assert!(tabs.close_instance(&instance("a")).is_none());
        let said = with_locale("fr", || instance_closed_text("Guitare solo (REAPER)"));
        assert_eq!(said, "Plugin fermé : Guitare solo (REAPER).");
    }

    #[test]
    fn a_remote_tab_is_named_after_its_track_and_two_tracks_of_one_name_get_a_number() {
        with_locale("en", || {
            let mut tabs: Tabs<Focus> = Tabs::new("Song", Session::new(Chain::empty()));
            let first = tabs.remote_tab_name(Some("Lead"), Some("REAPER"), None);
            assert_eq!(first, "Lead (REAPER)");
            tabs.open_remote(instance("a"), &first, Session::new(Chain::empty()));
            let second = tabs.remote_tab_name(Some("lead"), Some("REAPER"), None);
            assert_eq!(second, "lead (REAPER) (2)");
            tabs.open_remote(instance("b"), &second, Session::new(Chain::empty()));
            assert_eq!(
                tabs.remote_tab_name(Some("Lead"), Some("REAPER"), None),
                "Lead (REAPER) (3)"
            );
            // A tab renamed keeps its own name free for itself.
            assert_eq!(
                tabs.remote_tab_name(Some("Lead"), Some("REAPER"), Some(2)),
                "Lead (REAPER) (2)"
            );
            assert_eq!(tabs.remote_tab_name(Some("Rhythm"), None, None), "Rhythm");
        });
    }

    #[test]
    fn an_unnamed_instance_takes_the_first_free_instance_number() {
        with_locale("en", || {
            let mut tabs: Tabs<Focus> = Tabs::new("Song", Session::new(Chain::empty()));
            let names: Vec<String> = ["a", "b", "c"]
                .iter()
                .map(|id| {
                    let name = tabs.remote_tab_name(None, Some("REAPER"), None);
                    tabs.open_remote(instance(id), &name, Session::new(Chain::empty()));
                    name
                })
                .collect();
            assert_eq!(names, ["Instance 1", "Instance 2", "Instance 3"]);
            tabs.close(1).unwrap();
            assert_eq!(tabs.remote_tab_name(None, None, None), "Instance 1");
            tabs.close(1).unwrap();
            // "Instance 3" is still open: the next takes 1, never a second 3.
            assert_eq!(tabs.remote_tab_name(None, None, None), "Instance 1");
            let name = tabs.remote_tab_name(None, None, None);
            tabs.open_remote(instance("d"), &name, Session::new(Chain::empty()));
            assert_eq!(tabs.remote_tab_name(None, None, None), "Instance 2");
        });
    }

    #[test]
    fn an_instance_that_has_a_tab_opens_no_second_one() {
        let mut tabs = three_tabs();
        let again = tabs.open_remote(instance("a"), "Rhythm again", Session::new(Chain::empty()));
        assert_eq!(again, 1);
        assert_eq!(names(&tabs), ["Song", "Rhythm", "Lead"]);
        assert_eq!(tabs.find_remote(&instance("b")), Some(2));
    }

    /// Whether the attacks of the first block of the tab in front wait for the delay it declares: as
    /// its box shows it, and as the engine is told.
    fn aligned(tabs: &Tabs<Focus>) -> bool {
        let heard = tabs.current().session().heard();
        let node = &heard.roots()[0];
        let box_ = parameters::find(node, parameters::PITCH_ALIGNED).unwrap();
        let plan: serde_json::Value = serde_json::from_str(&plan_json(&heard)).unwrap();
        let shown = node.parameters.value(box_) == 1.0;
        assert_eq!(
            plan[0]["parameters"][parameters::PITCH_ALIGNED] == 1.0,
            shown
        );
        shown
    }

    /// Checks or unchecks that box, as the user does.
    fn choose(tabs: &mut Tabs<Focus>, value: f64) {
        let session = tabs.current_mut().session_mut();
        let node = session.chain().roots()[0].id;
        let id = parameters::PITCH_ALIGNED;
        assert_eq!(
            session.set_parameter(ParameterAddress { node, id }, value),
            Ok(true)
        );
    }

    /// The chain of the tab in front as a file gives it back.
    fn saved(tabs: &Tabs<Focus>) -> Project {
        let chain = tabs.current().session().chain().clone();
        let bytes = project::to_json(&Project { chain }, Path::new(""));
        project::parse(&bytes, Path::new("")).unwrap()
    }

    /// The local tab and an instance's, each with a pitch shifter just added.
    fn two_pitch_shifters() -> Tabs<Focus> {
        let mut tabs = three_tabs();
        for index in 0..2 {
            tabs.show(index, None);
            let session = tabs.current_mut().session_mut();
            session
                .add_block(Processor::Pitch, "Pitch shifter")
                .unwrap();
        }
        tabs
    }

    #[test]
    fn a_pitch_shifter_starts_its_attacks_at_once_in_the_local_tab_and_aligned_in_an_instance() {
        let mut tabs = two_pitch_shifters();
        assert!(aligned(&tabs), "in the instance");
        tabs.show(0, None);
        assert!(!aligned(&tabs), "in the local tab");
        // A chain the instance's host gives, then the same instance linking again.
        let chain = saved(&tabs).chain;
        tabs.show(1, None);
        let session = tabs.current_mut().session_mut();
        session.take_host_chain(chain.clone(), InputMode::Average);
        assert!(aligned(&tabs));
        tabs.link(instance("a"), false, "ignored", Session::new(chain));
        assert!(aligned(&tabs));
    }

    #[test]
    fn a_box_never_touched_follows_the_place_and_one_touched_follows_the_chain() {
        let mut tabs = two_pitch_shifters();
        let from_instance = saved(&tabs);
        tabs.show(0, None);
        let from_local = saved(&tabs);
        let open = |tabs: &mut Tabs<Focus>, index, project: &Project| {
            tabs.show(index, None);
            tabs.current_mut()
                .open_copy(Path::new("x"), project.clone());
        };
        open(&mut tabs, 1, &from_local);
        assert!(
            aligned(&tabs),
            "saved in the local tab, opened in an instance"
        );
        open(&mut tabs, 0, &from_instance);
        assert!(
            !aligned(&tabs),
            "saved in an instance, opened in the local tab"
        );
        // Unchecked in the instance: so in the local tab, and back.
        tabs.show(1, None);
        choose(&mut tabs, 0.0);
        assert!(!aligned(&tabs));
        let chosen = saved(&tabs);
        open(&mut tabs, 0, &chosen);
        assert!(!aligned(&tabs));
        let again = saved(&tabs);
        open(&mut tabs, 1, &again);
        assert!(!aligned(&tabs), "unchecked by hand, everywhere");
        // Checked, then put back by hand where the local tab starts it: chosen all the same.
        open(&mut tabs, 0, &from_local);
        choose(&mut tabs, 1.0);
        let chosen = saved(&tabs);
        open(&mut tabs, 1, &chosen);
        assert!(aligned(&tabs));
        tabs.show(0, None);
        choose(&mut tabs, 0.0);
        let chosen = saved(&tabs);
        open(&mut tabs, 1, &chosen);
        assert!(!aligned(&tabs));
    }

    #[test]
    fn a_box_changed_is_undone_in_one_step_and_is_never_touched_again() {
        let mut tabs = two_pitch_shifters();
        choose(&mut tabs, 0.0);
        assert!(tabs.current_mut().session_mut().undo());
        assert!(aligned(&tabs));
        let project = saved(&tabs);
        tabs.show(0, None);
        tabs.current_mut().open_copy(Path::new("x"), project);
        assert!(!aligned(&tabs), "nothing of the choice undone is saved");
    }

    #[test]
    fn a_block_preset_and_a_host_state_carry_the_box_only_once_touched() {
        let mut tabs = two_pitch_shifters();
        for (chosen, in_local, in_instance) in [(None, false, true), (Some(0.0), false, false)] {
            if let Some(value) = chosen {
                choose(&mut tabs, value);
            }
            let block = tabs.current().session().chain().roots()[0].clone();
            let preset = presets::to_json(&Preset::of(&block).unwrap(), Path::new(""));
            let preset = presets::parse(&preset, Path::new("")).unwrap();
            let project = Project {
                chain: tabs.current().session().chain().clone(),
            };
            let package = state_package::build(
                &project,
                Path::new(""),
                "N",
                &instance("a"),
                InputMode::Average,
                &mut |_, _| unreachable!(),
            )
            .unwrap();
            let state = state_package::read(&package).unwrap();
            let told = &state.plan[0]["parameters"][parameters::PITCH_ALIGNED];
            assert_eq!(*told == 1.0, in_instance, "what the plugin plays alone");
            let bytes = serde_json::to_vec(&state.project).unwrap();
            let held = project::parse(&bytes, Path::new("")).unwrap();
            let mut others = three_tabs();
            for (index, expected) in [(0, in_local), (1, in_instance)] {
                others.show(index, None);
                others.current_mut().open_copy(Path::new("x"), held.clone());
                assert_eq!(aligned(&others), expected, "the host's state, tab {index}");
                let session = others.current_mut().session_mut();
                session.replace(Chain::empty());
                let block = presets::check(preset.clone()).new_block("P").unwrap();
                session.replace(Chain::new(vec![block]).unwrap());
                assert_eq!(aligned(&others), expected, "the preset, tab {index}");
            }
        }
    }

    #[test]
    fn a_copy_of_an_instance_linked_now_gets_a_fresh_identifier_and_a_tab_of_its_own() {
        let mut tabs = three_tabs();
        let linked = tabs.link(
            instance("a"),
            true,
            "Rhythm (2)",
            Session::new(Chain::empty()),
        );
        assert!(linked.opened);
        assert_eq!(linked.index, 3);
        assert_ne!(linked.instance, instance("a"));
        assert_eq!(names(&tabs), ["Song", "Rhythm", "Lead", "Rhythm (2)"]);
        assert_eq!(tabs.find_remote(&instance("a")), Some(1));
        assert_eq!(tabs.find_remote(&linked.instance), Some(3));
        let other = tabs.link(
            instance("a"),
            true,
            "Rhythm (3)",
            Session::new(Chain::empty()),
        );
        assert_ne!(
            other.instance, linked.instance,
            "each copy its own identifier"
        );
        assert_eq!(tabs.current_index(), 0, "the tab in front stays");
    }

    #[test]
    fn an_instance_linking_again_takes_the_chain_its_host_restored_mode_included() {
        let mut tabs = three_tabs();
        tabs.show(1, None);
        tabs.current_mut().session_mut().add("Old amp").unwrap();
        assert!(tabs.current_mut().session_mut().copy());
        let restored = Chain::new(vec![Node::block("Restored amp")]).unwrap();
        let linked = tabs.link(
            instance("a"),
            false,
            "ignored",
            Session::new(restored).with_input_mode(InputMode::DualMono),
        );
        assert_eq!(
            linked,
            Linked {
                index: 1,
                instance: instance("a"),
                opened: false
            }
        );
        assert_eq!(
            names(&tabs),
            ["Song", "Rhythm", "Lead"],
            "its tab keeps its name"
        );
        let session = tabs.current_mut().session_mut();
        let roots: Vec<&str> = session
            .chain()
            .roots()
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert_eq!(roots, ["Restored amp"]);
        assert_eq!(session.input_mode(), InputMode::DualMono);
        assert!(!session.undo(), "no undo brings the old chain back");
        assert!(session.paste(), "the clipboard stays with the tab in front");
    }

    #[test]
    fn a_block_copied_in_one_tab_pastes_in_another() {
        let mut tabs = three_tabs();
        tabs.current_mut().session_mut().add("Amp").unwrap();
        assert!(tabs.current_mut().session_mut().copy());
        // Local to remote.
        tabs.next(None);
        assert!(tabs.current_mut().session_mut().paste());
        let rhythm: Vec<String> = tabs
            .current()
            .session()
            .chain()
            .roots()
            .iter()
            .map(|n| n.name.clone())
            .collect();
        assert_eq!(rhythm, ["Amp"]);
        // Remote to remote, through Ctrl+digit, and the tab closed meanwhile keeps nothing back.
        tabs.current_mut().session_mut().add("Drive").unwrap();
        assert!(tabs.current_mut().session_mut().copy());
        tabs.close_current().unwrap();
        assert_eq!(tabs.current().name(), "Lead");
        assert!(tabs.current_mut().session_mut().paste());
        tabs.go_to(1, None).unwrap();
        assert!(tabs.current_mut().session_mut().paste());
        let song: Vec<String> = tabs
            .current()
            .session()
            .chain()
            .roots()
            .iter()
            .map(|n| n.name.clone())
            .collect();
        assert_eq!(song, ["Amp", "Drive"]);
        tabs.go_to(2, None).unwrap();
        let lead = tabs.current().session().chain().roots();
        assert_eq!(
            lead.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(),
            ["Drive"]
        );
    }

    #[test]
    fn the_refusals_are_said_in_the_interface_language() {
        with_locale("fr", || {
            assert_eq!(TabError::NoSuchTab(4).text(), "Il n’y a pas d’onglet 4.");
            assert_eq!(TabError::LocalTab.text(), "L’onglet local ne se ferme pas.");
        });
    }
}
