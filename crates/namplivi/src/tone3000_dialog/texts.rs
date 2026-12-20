//! The dialog's texts: its labels, the help F1 says on each control, and what it says of what
//! happened.

use namplivi_core::availability::Hindrance;
use namplivi_core::text::{fill, t};
use namplivi_core::tone3000::ACTIVATE;

use crate::platform;

pub(super) fn title() -> String {
    t("Browse TONE3000")
}

/// The labels with a mnemonic.
pub(super) struct Labels {
    pub(super) sign_in: String,
    pub(super) with_code: String,
    pub(super) code: String,
    pub(super) copy_code: String,
    pub(super) open_page: String,
    pub(super) list: String,
    pub(super) kind: String,
    pub(super) gears: String,
    pub(super) architecture: String,
    pub(super) filter: String,
    pub(super) tones: String,
    pub(super) sheet: String,
    pub(super) search: String,
    pub(super) sort: String,
    pub(super) models: String,
}

impl Labels {
    pub(super) fn new() -> Labels {
        Labels {
            sign_in: t("&Sign in to TONE3000"),
            with_code: t("Sign in with a &code"),
            code: fill(&t("Code to &type at {0}"), &[ACTIVATE]),
            copy_code: t("Co&py the code"),
            // TRANSLATORS: The button that copies the code, then opens the page where it is typed.
            open_page: t("Open the sign-&in page"),
            list: t("&List"),
            kind: t("T&ype"),
            // TRANSLATORS: The list of the categories of gear TONE3000's tones are filtered by, a
            // check box each.
            gears: t("&Gear"),
            architecture: t("A&rchitecture"),
            filter: t("&Filter"),
            tones: t("To&nes"),
            sheet: t("Tone &details"),
            // TRANSLATORS: The field where the text to search TONE3000 for is typed.
            search: t("S&earch"),
            sort: t("S&ort by"),
            // TRANSLATORS: The list of the models of the tone opened, a check box each.
            models: t("&Models"),
        }
    }
}

/// What F1 says in the window, on a control without a help of its own.
pub(super) fn help() -> String {
    fill(
        &t(
            "Sign in to your TONE3000 account, then browse its tones: the list, the type, the gear, the architecture, the filter and the order choose what is shown. Enter on a tone opens it, to download its models; {0} adds it to the favorites or removes it. Escape goes back, then closes the window.",
        ),
        &[&favorite_key()],
    )
}

/// The chord that puts a tone into the favorites or takes it out, as this system writes it.
fn favorite_key() -> String {
    namplivi_core::dialog_keys::DialogKey::Favorite.written(platform::current())
}

pub(super) fn sign_in_help() -> String {
    t(
        "Opens TONE3000's sign-in page in the browser; once signed in there, the browser comes back to Namplivi.",
    )
}

pub(super) fn with_code_help() -> String {
    t(
        "Gives a code to type on TONE3000's activation page, for when the browser cannot come back to Namplivi.",
    )
}

pub(super) fn code_help() -> String {
    t("The code to type on TONE3000's activation page to sign in.")
}

pub(super) fn copy_code_help() -> String {
    t("Copies the code to the clipboard.")
}

pub(super) fn open_page_help() -> String {
    t(
        "Copies the code, then opens the activation page in the browser, with the code already filled in.",
    )
}

pub(super) fn list_help() -> String {
    t(
        "Which tones are shown: a search, the favorites, the trending tones, the new ones, or those downloaded with this account.",
    )
}

pub(super) fn kind_help() -> String {
    t("Shows the tones of NAM models, of impulse responses, or both.")
}

pub(super) fn gears_help() -> String {
    t(
        "Shows only the tones of the checked categories of gear; none checked shows them all. Space checks a category, Enter asks for the list again.",
    )
}

pub(super) fn architecture_help() -> String {
    t("Shows only the NAM models of this architecture.")
}

pub(super) fn filter_help() -> String {
    t(
        "The text the list is filtered by; for a search, the words to look for, then Enter. Unavailable for a list that is not filtered.",
    )
}

pub(super) fn sort_help() -> String {
    t("The order of a search's results.")
}

pub(super) fn tones_help() -> String {
    fill(
        &t(
            "The tones of the list: Enter opens one, to download its models; {0} adds it to the favorites or removes it.",
        ),
        &[&favorite_key()],
    )
}

pub(super) fn models_help() -> String {
    t(
        "The models of the opened tone: Space checks the ones to download. Escape goes back to the tones.",
    )
}

pub(super) fn sheet_help() -> String {
    t("What TONE3000 says of the selected tone.")
}

pub(super) fn favorite_help() -> String {
    t("Adds the opened tone to the favorites, or removes it from them.")
}

pub(super) fn download_help() -> String {
    t(
        "Downloads the checked models into the models folder, or the impulse responses into theirs. Escape cancels a download under way.",
    )
}

pub(super) fn powered_help() -> String {
    t("Opens TONE3000's site in the browser.")
}

/// What the dialog says without a session, as the refused sign-out does.
pub(super) fn not_signed_in_text() -> String {
    Hindrance::SignedOut.refusal().unwrap_or_default()
}

/// What the announcement and the dialog say once the account is signed in.
pub fn signed_in_text(account: &str) -> String {
    fill(&t("Signed in to TONE3000 as {0}."), &[account])
}

/// What the dialog says once the code is in the clipboard.
pub fn code_copied_text() -> String {
    t("Code copied.")
}

/// What the dialog says when the clipboard refused the code.
pub fn code_not_copied_text() -> String {
    t("The code could not be copied.")
}

/// The label of the opened tone's button, by whether the tone is in the favorites.
pub(super) fn favorite_button_text(favorite: bool) -> String {
    if favorite {
        t("Remove from favorites")
    } else {
        t("Add to favorites")
    }
}

/// What the dialog says once a tone was added to the favorites, or removed from them.
pub fn favorite_text(favorite: bool) -> String {
    if favorite {
        t("Added to favorites.")
    } else {
        t("Removed from favorites.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::mnemonics::assert_unique_in_every_language;

    /// Every label with a mnemonic: no two may share a letter.
    fn labels() -> Vec<String> {
        let l = Labels::new();
        vec![
            l.sign_in,
            l.with_code,
            l.code,
            l.copy_code,
            l.open_page,
            l.list,
            l.kind,
            l.gears,
            l.architecture,
            l.filter,
            l.tones,
            l.sheet,
            l.search,
            l.sort,
            l.models,
        ]
    }

    #[test]
    fn the_dialog_letters_are_unique_in_every_language() {
        assert_unique_in_every_language(labels);
    }
}
