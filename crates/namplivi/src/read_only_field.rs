//! The field of one line that shows a value the user reads and copies and cannot change.

use wxdragon::prelude::*;

use crate::platform;

/// A read-only field of one line in `parent`, which Tab stops on. `label` is the text of the label
/// created just before it, which names it.
pub fn read_only_field(parent: &Panel, label: &str) -> TextCtrl {
    let field = platform::read_only_field(parent);
    platform::name_by_its_label(&field, &namplivi_core::text::plain(label));
    field
}
