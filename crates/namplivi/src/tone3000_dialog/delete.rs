//! Deleting a download, in the list of the account's downloads: the key `DialogKey::DeleteDownload`
//! and the context menu send the tone's folder to the system's bin. Files of it that a chain open
//! still plays are named first, and taken out of it once the user agrees and the folder is gone.
//! The tone stays in the list, which is the account's, without its mention of the disk.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use namplivi_core::dialog_keys::DialogKey;
use namplivi_core::log::LogKind;
use namplivi_core::tone3000::deletion::{not_deleted_text, nothing_to_delete_text};
use namplivi_core::tone3000::tones::List;
use wxdragon::event::MenuEvents;
use wxdragon::prelude::*;

use super::controls::Controls;
use super::download::Downloader;
use super::listen::Listener;
use super::listing::Browse;
use super::{ChainSide, Outcome, agreed, texts};
use crate::app_log;
use crate::platform;
#[cfg(not(target_os = "macos"))]
use crate::platform::{MenuSeen, MenuWatch};

/// The menu's item, below wxWidgets' own ids and the commands': its event stops at the list.
const DELETE_ITEM: i32 = 1000;

/// The list's context menu, which wxDragon does not give a `ListBox`.
struct Menus(ListBox);

impl WxEvtHandler for Menus {
    unsafe fn get_event_handler_ptr(&self) -> *mut wxdragon::ffi::wxd_EvtHandler_t {
        // SAFETY: the list's own handler, valid while it lives.
        unsafe { self.0.get_event_handler_ptr() }
    }
}

impl MenuEvents for Menus {}

pub(super) struct Deletions {
    dialog: Dialog,
    controls: Rc<Controls>,
    browse: Rc<RefCell<Browse>>,
    downloader: Rc<Downloader>,
    listener: Rc<Listener>,
    chain: Rc<dyn ChainSide>,
    on: Rc<dyn Fn(&Outcome)>,
}

impl Deletions {
    pub(super) fn bind(
        dialog: &Dialog,
        controls: Rc<Controls>,
        browse: Rc<RefCell<Browse>>,
        downloader: Rc<Downloader>,
        listener: Rc<Listener>,
        chain: Rc<dyn ChainSide>,
        on: Rc<dyn Fn(&Outcome)>,
    ) {
        let me = Rc::new(Deletions {
            dialog: *dialog,
            controls,
            browse,
            downloader,
            listener,
            chain,
            on,
        });
        let tones = me.controls.tones.list;
        tones.on_key_down({
            let me = me.clone();
            move |event| {
                let deletes = matches!(&event, WindowEventData::Keyboard(key)
                if crate::window::chord_of(&key.event)
                    == Some(DialogKey::DeleteDownload.chord(platform::current()))
                    // A Mac's Forward Delete too, as on the chain, and the keypad's.
                    || matches!(
                        key.get_key_code(),
                        Some(WXK_DELETE | WXK_NUMPAD_DELETE)
                    ))
                    && me.offered();
                if deletes {
                    me.delete();
                }
                event.skip(!deletes);
            }
        });
        Menus(tones).on_context_menu(move |event| {
            let at_pointer = event.get_context_position().is_some();
            if me.offered() {
                me.show_menu(at_pointer);
            }
        });
    }

    /// Whether the list shown is that of the account's downloads, the only one that deletes.
    fn offered(&self) -> bool {
        self.browse.borrow().choices.list == List::Downloaded
    }

    /// The folder of the tone selected, if it is on the disk.
    fn folder(&self) -> Option<PathBuf> {
        self.downloader.folder_of(&self.downloader.target()?.tone)
    }

    /// The menu under the pointer, on the tone there, or beside the list when a key asks for it.
    fn show_menu(&self, at_pointer: bool) {
        let tones = self.controls.tones.list;
        if at_pointer {
            let Some(row) = platform::list_row_under_pointer(&tones) else {
                return;
            };
            if tones.get_selection() != Some(row) {
                tones.set_selection(row, true);
                self.controls.show_selected(&self.browse.borrow());
            }
        }
        let item = format!("{}\t{}", texts::delete_text(), texts::delete_key());
        let mut menu = Menu::builder().append_item(DELETE_ITEM, &item, "").build();
        menu.enable_item(DELETE_ITEM, self.folder().is_some());
        let chosen = Rc::new(std::cell::Cell::new(false));
        let token = tones.bind_internal(EventType::MENU, {
            let chosen = chosen.clone();
            move |_| chosen.set(true)
        });
        let beside = (!at_pointer).then(|| tones.client_to_screen(Point::new(8, 8)));
        // The release of an Enter that chose comes to the list after the menu, where it would open
        // the tone. The system chords run in the menu's own loop, so that the emergency mute stays
        // within reach.
        #[cfg(not(target_os = "macos"))]
        let watch = MenuWatch::install({
            let downloader = self.downloader.clone();
            move |seen| match seen {
                MenuSeen::Enter(_) => downloader.enter_taken(),
                MenuSeen::Message => crate::run_waiting_system_chords(),
            }
        });
        tones.popup_menu(&mut menu, beside);
        // Where no menu is watched it has no Drop.
        #[cfg(not(target_os = "macos"))]
        #[cfg_attr(not(windows), allow(clippy::drop_non_drop))]
        drop(watch);
        tones.unbind(token);
        menu.destroy_menu();
        if chosen.get() {
            self.delete();
        }
    }

    fn delete(&self) {
        if self.downloader.target().is_none() {
            return;
        }
        let refuse = |text: String| (self.on)(&Outcome::Refused(text));
        let Some(folder) = self.folder() else {
            return refuse(nothing_to_delete_text());
        };
        // It may be writing there.
        if self.downloader.is_running() {
            return refuse(texts::under_way_text());
        }
        let files = self.chain.files_played(&folder);
        if let Some(question) = self.chain.question_before_deleting(&files)
            && !agreed(&self.dialog, &question, "delete a download in the chain")
        {
            return;
        }
        self.listener.stop();
        if let Err(reason) = platform::move_to_bin(&folder, self.dialog.get_handle()) {
            app_log::write(
                LogKind::Error,
                &format!("TONE3000: {} not deleted: {reason}", folder.display()),
            );
            self.downloader.refresh_disk();
            return refuse(not_deleted_text(&reason));
        }
        app_log::write(
            LogKind::Event,
            &format!("TONE3000: {} in the bin", folder.display()),
        );
        self.chain.take_out(&files);
        self.downloader.refresh_disk();
        (self.on)(&Outcome::Deleted);
    }
}
