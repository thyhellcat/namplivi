//! macOS: the native outline of wxWidgets' data view control, an `NSOutlineView`, with one
//! column whose cell is a check box titled with the row's text, as the chain and the TONE3000
//! dialog's lists show it. VoiceOver reads each row's name and state from AppKit itself.

use wxdragon::prelude::*;
use wxdragon::widgets::dataview::{
    DataViewAlign, DataViewCellMode, DataViewCheckIconTextRenderer, DataViewColumn,
    DataViewColumnFlags, DataViewCtrl, DataViewStyle,
};

use crate::platform;

/// A check-and-label outline in `parent`, its model associated by `associate`. The check box is
/// model column 0.
pub fn check_outline(parent: &Panel, associate: impl FnOnce(&DataViewCtrl)) -> DataViewCtrl {
    let outline = DataViewCtrl::builder(parent)
        .with_style(DataViewStyle::Single | DataViewStyle::NoHeader)
        .build();
    outline.append_column(DataViewColumn::new(
        "",
        DataViewCheckIconTextRenderer::new(DataViewCellMode::Activatable, DataViewAlign::Left),
        // The model column is the column's position on screen: wxWidgets on macOS takes the
        // column a value changed in as a position, and one past the last column throws an
        // Objective-C exception, which aborts the process with Rust code on the stack.
        0,
        300,
        DataViewAlign::Left,
        DataViewColumnFlags::Resizable,
    ));
    associate(&outline);
    platform::outline_two_state_boxes(outline.get_handle());
    // Tab and Shift+Tab pass over the native outline otherwise.
    outline.enable_focus_from_keyboard();
    outline
}
