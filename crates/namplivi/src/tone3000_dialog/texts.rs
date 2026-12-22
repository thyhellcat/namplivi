//! The dialog's texts: its labels, the help F1 says on each control, and what it says of what
//! happened.

use namplivi_core::availability::Hindrance;
use namplivi_core::dialog_keys::DialogKey;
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
    pub(super) verified: String,
    pub(super) calibrated: String,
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
            // TRANSLATORS: A check box: only the tones of creators TONE3000 verified are shown.
            verified: t("&Verified creators only"),
            // TRANSLATORS: A check box: only the tones with a calibrated model are shown, one that
            // says at which input level it was captured.
            calibrated: t("C&alibrated models only"),
            // TRANSLATORS: The list of the models of the tone opened, a check box each.
            models: t("&Models"),
        }
    }
}

/// What F1 says in the window, on a control without a help of its own.
pub(super) fn help() -> String {
    fill(
        &t(
            "Finds NAM models and impulse responses on TONE3000, to try them in your chain, load them or download them. In the list of tones, Enter shows the models of a tone. {0} adds it to your favorites or removes it.",
        ),
        &[&favorite_key()],
    )
}

/// The chord that puts a tone into the favorites or takes it out, as this system writes it.
fn favorite_key() -> String {
    DialogKey::Favorite.written(platform::current())
}

/// The key that deletes a download, as this system writes it.
pub(super) fn delete_key() -> String {
    DialogKey::DeleteDownload.written(platform::current())
}

/// The item of the context menu that deletes a download.
pub(super) fn delete_text() -> String {
    t("&Delete the download")
}

/// Why a download is not deleted while another runs.
pub(super) fn under_way_text() -> String {
    t("A download is in progress. Wait for it to finish, or press Escape to cancel it.")
}

pub(super) fn sign_in_help() -> String {
    t(
        "Opens TONE3000 in your browser, where you sign in or create an account. Come back to Namplivi afterwards.",
    )
}

pub(super) fn with_code_help() -> String {
    t(
        "Gives you a code to type on the TONE3000 site. Use it when signing in through the browser does not work.",
    )
}

pub(super) fn code_help() -> String {
    t(
        "Signs you in once it is typed on the TONE3000 site. You can also type it on your phone or another computer.",
    )
}

pub(super) fn copy_code_help() -> String {
    t("Copies the code to the clipboard.")
}

pub(super) fn open_page_help() -> String {
    t(
        "Copies the code, then opens the sign-in page in your browser. The code is already filled in there.",
    )
}

pub(super) fn list_help() -> String {
    let written = |key: DialogKey| key.written(platform::current());
    // TRANSLATORS: {0} and {1} are the shortcuts to the next and to the previous tab.
    fill(
        &t(
            "Chooses which tones are shown, such as your favorites or the new ones. {0} and {1} go to the next and the previous tab from anywhere in the window.",
        ),
        &[
            &written(DialogKey::NextTab),
            &written(DialogKey::PreviousTab),
        ],
    )
}

pub(super) fn kind_help() -> String {
    t("Shows the tones of NAM models, of impulse responses, or both.")
}

pub(super) fn gears_help() -> String {
    t(
        "Shows only the gear you check. To uncheck everything at once, uncheck All. When you have finished, press Enter to update the list.",
    )
}

pub(super) fn architecture_help() -> String {
    t(
        "Chooses the generation of NAM models to show. A2 is the most recent. If you cannot find an older tone, try A1.",
    )
}

pub(super) fn filter_help() -> String {
    t("Type what you are looking for, such as an amp or a creator, then press Enter.")
}

pub(super) fn sort_help() -> String {
    t("Chooses the order of the search results.")
}

pub(super) fn verified_help() -> String {
    t("Shows only the tones of the creators TONE3000 verified.")
}

pub(super) fn calibrated_help() -> String {
    t(
        "Shows only the tones with a model that says the level it was captured at. If you have set the maximum input level of your audio interface, such a model distorts about as much as the original amp.",
    )
}

pub(super) fn tones_help() -> String {
    fill(
        &t(
            "Enter shows the models of the tone, so that you can choose one. {0} adds the tone to your favorites or removes it. In your downloads, {1} deletes its files from this computer.",
        ),
        &[&favorite_key(), &delete_key()],
    )
}

pub(super) fn models_help() -> String {
    t(
        "Check the models to download. To listen to a model or load it, select it, checked or not. Escape goes back to the tones.",
    )
}

pub(super) fn sheet_help() -> String {
    t("What TONE3000 says about the selected tone.")
}

pub(super) fn open_on_site() -> String {
    // TRANSLATORS: The button that opens the page of the selected tone on TONE3000's site.
    t("Open the tone's page on TONE3000")
}

pub(super) fn open_on_site_help() -> String {
    t("Opens the page of the tone on the TONE3000 site, in your browser.")
}

pub(super) fn favorite_help() -> String {
    t(
        "Adds the tone to the favorites of your TONE3000 account, or removes it. The Favorites tab shows them all.",
    )
}

pub(super) fn download_help() -> String {
    t(
        "Downloads the models of the tone that have the chosen architecture, or only those you checked if you opened it. They go into your models folder or your impulse responses folder. Escape cancels a download in progress.",
    )
}

/// The label of the button that listens to a tone, and stops.
pub(super) fn listen_text(listening: bool) -> String {
    if listening {
        t("Stop listening")
    } else {
        // TRANSLATORS: The button that plays the selected tone before it is downloaded.
        t("Listen")
    }
}

pub(super) fn listen_help() -> String {
    t(
        "Tries the tone in place of the selected block, without changing your chain. If that block does not take this kind of file, you hear the tone in a new block after it. Press this button again to stop. From the list, you hear the first model of the chosen architecture; to try another one, open the tone with Enter.",
    )
}

pub(super) fn load_text() -> String {
    t("Load into the selected block")
}

pub(super) fn load_help() -> String {
    t(
        "Puts the tone into the selected block of your chain, downloading it if needed, then closes the window. From the list, it takes the first model of the chosen architecture; to choose another one, open the tone with Enter.",
    )
}

pub fn add_text() -> String {
    t("Add as a new block")
}

pub(super) fn add_help() -> String {
    t(
        "Adds a block with this tone after the selected block, downloading the tone if needed, then closes the window. From the list, it takes the first model of the chosen architecture; to choose another one, open the tone with Enter.",
    )
}

/// What a button says, pressed with no tone to act on.
pub(super) fn no_tone_text() -> String {
    t("No tone is selected.")
}

/// What the button of the tone's page says of a tone that has none.
pub(super) fn no_page_text() -> String {
    t("This tone has no page on TONE3000.")
}

/// What is said of a downloaded file that cannot be loaded, `reason` saying why.
pub(super) fn unreadable_text(file: &str, reason: &str) -> String {
    fill(&t("{0} cannot be loaded: {1}"), &[file, reason])
}

pub(super) fn powered_help() -> String {
    t("Opens the TONE3000 site in your browser.")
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
            l.verified,
            l.calibrated,
            l.models,
        ]
    }

    #[test]
    fn the_dialog_letters_are_unique_in_every_language() {
        assert_unique_in_every_language(labels);
    }
}
