//! The tests of `manual`.

use super::*;
use crate::platform::Platform;
use crate::text::with_locale;

const PLATFORMS: [Platform; 2] = [Platform::Windows, Platform::Mac];

/// The page of each language.
fn each_page(check: impl Fn(&'static str, &str)) {
    for code in codes() {
        with_locale(code, || check(code, &page(code)));
    }
}

/// The text between `before` and the next `after`, in `text`.
fn between<'a>(text: &'a str, before: &str, after: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(before)?;
    rest.split_once(after).map(|(inside, _)| inside)
}

/// The headings of `page`: each one's level, its id and its text.
fn headings(page: &str) -> Vec<(u32, Option<String>, String)> {
    page.match_indices("<h")
        .filter_map(|(at, _)| {
            let level = page[at + 2..].chars().next()?.to_digit(10)?;
            let (tag, rest) = page[at..].split_once('>')?;
            let text = rest.split_once(&format!("</h{level}>"))?.0;
            let id = between(tag, "id=\"", "\"").map(String::from);
            Some((level, id, text.to_string()))
        })
        .collect()
}

/// The list of links to `headings`, as a page writes it.
fn list_of(headings: &[&(u32, Option<String>, String)]) -> String {
    let items: String = headings
        .iter()
        .map(|(_, id, text)| {
            let id = id.as_deref().expect("an id");
            format!("<li><a href=\"#{id}\">{text}</a></li>\n")
        })
        .collect();
    format!("<ul>\n{items}</ul>\n")
}

/// Rows of a shortcut table: each command's label and its chords.
type Rows = Vec<(String, String)>;

/// The chapters of `page` that hold shortcut tables: each one's title, the systems the tables'
/// headings name, and all their rows.
fn tables(page: &str) -> Vec<(String, Vec<Platform>, Rows)> {
    page.split("<h2 ")
        .skip(1)
        .filter(|chapter| chapter.contains("<table>"))
        .map(|chapter| {
            let title = between(chapter, ">", "</h2>").expect("a title");
            let systems = headings(chapter)
                .into_iter()
                .filter(|(level, ..)| *level == 3)
                .map(|(_, _, text)| {
                    PLATFORMS
                        .into_iter()
                        .find(|system| text.ends_with(&format!("{system:?}")))
                        .unwrap_or_else(|| panic!("the table {text:?} names no system"))
                })
                .collect();
            (title.to_string(), systems, rows_of(chapter))
        })
        .collect()
}

/// The rows of the tables of `page` that give the keys of `system`.
fn rows(page: &str, system: Platform) -> Rows {
    tables(page)
        .into_iter()
        .find(|(_, systems, _)| systems.contains(&system))
        .expect("the system's tables")
        .2
}

fn rows_of(page: &str) -> Rows {
    page.split("<tr><td>")
        .skip(1)
        .map(|row| {
            let row = &row[..row.find("</td></tr>").expect("a closed row")];
            let (label, chords) = row.split_once("</td><td>").expect("two cells");
            (label.replace("&amp;", "&"), chords.replace("&amp;", "&"))
        })
        .collect()
}

#[test]
fn each_shortcut_table_lists_every_chord_of_the_registry_for_the_system_it_names() {
    each_page(|code, page| {
        let tables = tables(page);
        let named: Vec<Platform> = tables.iter().map(|(_, systems, _)| systems[0]).collect();
        assert_eq!(named, PLATFORMS, "{code}");
        for (title, systems, mut found) in tables {
            let system = systems[0];
            assert!(systems.iter().all(|s| *s == system), "{code}: {title}");
            for (word, named) in [("Windows", Platform::Windows), ("Mac", Platform::Mac)] {
                assert!(
                    !title.contains(word) || system == named,
                    "{code}: the chapter {title:?} gives the keys of {system:?}"
                );
            }
            let registry = Registry::standard(languages().len(), system);
            let row = |c: &Command| {
                let mut chords = vec![c.chord.or(c.system).unwrap().written(system)];
                chords.extend(c.aliases.iter().map(|a| a.written(system)));
                (without_mnemonic(&command_label(c.id)), chords.join(" / "))
            };
            let (tabs, others): (Vec<&Command>, Vec<&Command>) = registry
                .commands()
                .iter()
                .filter(|c| c.chord.is_some() || c.system.is_some())
                .partition(|c| matches!(c.id, CommandId::GoToTab(_)));

            // The nine tabs share one row, from the first to the last.
            let (first, last) = (row(tabs[0]), row(tabs[8]));
            assert_eq!(tabs.len(), 9);
            let at = found
                .iter()
                .position(|(label, _)| label.contains(&first.0))
                .expect("the tabs' row");
            let (label, chords) = found.remove(at);
            assert!(label.contains(&last.0), "{code}: {label}");
            assert!(chords.contains(&first.1), "{code}: {chords}");
            assert!(chords.contains(&last.1), "{code}: {chords}");

            // The tables go menu by menu, the registry in its own order: compare as sets.
            let mut wanted: Vec<_> = others.into_iter().map(row).collect();
            found.sort();
            wanted.sort();
            assert_eq!(
                found.len(),
                wanted.len(),
                "{code}: one row per command with a chord"
            );
            for ((label, chords), (wanted_label, wanted_chords)) in found.iter().zip(&wanted) {
                assert_eq!(label, wanted_label, "{code}");
                assert!(
                    chords.starts_with(wanted_chords.split(" / ").next().unwrap()),
                    "{code}: {label} is written {chords:?}, the registry says {wanted_chords:?}"
                );
            }
        }
    });
}

#[test]
fn the_tables_name_the_menu_and_the_system_and_give_the_tabs_one_row() {
    let page = with_locale("fr", || page("fr"));
    let titles: Vec<String> = headings(&page).into_iter().map(|(_, _, t)| t).collect();
    for title in [
        "Menu Fichier, Windows",
        "Hors des menus, Windows",
        "Menu Fichier, Mac",
        "Hors des menus, Mac",
    ] {
        assert!(titles.iter().any(|t| t == title), "{title}");
    }
    for (system, chords) in [
        (Platform::Windows, "Ctrl+1 à Ctrl+9"),
        (Platform::Mac, "Commande + 1 à Commande + 9"),
    ] {
        let row = ("Onglet 1 à Onglet 9".to_string(), chords.to_string());
        assert!(rows(&page, system).contains(&row), "{system:?}");
    }
}

#[test]
fn the_emergency_mute_says_its_chord_answers_outside_the_window() {
    with_locale("fr", || {
        let row = |platform| {
            rows(&page("fr"), platform)
                .into_iter()
                .find(|(label, _)| label == "Coupure d'urgence" || label == "Coupure d’urgence")
                .expect("the emergency mute's row")
                .1
        };
        assert_eq!(
            row(Platform::Windows),
            "Ctrl+Maj+Espace, aussi hors de la fenêtre"
        );
        assert_eq!(
            row(Platform::Mac),
            "Contrôle + Maj + Barre d’espace, aussi hors de la fenêtre"
        );
    });
}

#[test]
fn every_heading_below_the_title_has_an_id_of_its_own_and_every_inside_link_reaches_one() {
    each_page(|code, page| {
        let headings = headings(page);
        assert_eq!(headings.iter().filter(|h| h.0 == 1).count(), 1, "{code}");
        let mut ids = std::collections::HashSet::new();
        for (level, id, text) in &headings {
            match id {
                Some(id) => assert!(ids.insert(id.as_str()), "{code}: {id} twice"),
                None => assert_eq!(*level, 1, "{code}: {text} has no id"),
            }
        }
        for link in page.split("href=\"#").skip(1) {
            let target = link.split('"').next().unwrap();
            assert!(ids.contains(target), "{code}: no heading for #{target}");
        }
    });
}

#[test]
fn the_contents_lists_are_true_to_the_headings() {
    each_page(|code, page| {
        let contents = between(page, "<nav ", "</nav>").expect("the contents list");
        let headings = headings(page);
        let chapters: Vec<_> = headings
            .iter()
            .filter(|h| h.0 == 2 && h.1.as_deref() != Some("contents"))
            .collect();
        assert!(contents.ends_with(&list_of(&chapters)), "{code}");
        for (at, (level, _, text)) in headings.iter().enumerate() {
            let below: Vec<_> = headings[at + 1..]
                .iter()
                .take_while(|h| h.0 > *level)
                .filter(|h| h.0 == level + 1)
                .collect();
            if *level == 1 || below.len() < 4 {
                continue;
            }
            let first = format!("id=\"{}\"", below[0].1.as_deref().unwrap());
            let before = &page[..page.find(&first).unwrap()];
            let before = &before[..before.rfind("<h").unwrap()];
            assert!(before.ends_with(&list_of(&below)), "{code}: {text}");
        }
    });
}

#[test]
fn a_page_takes_the_ids_its_source_gives_and_lists_what_its_long_chapters_hold() {
    let source = "# M\n\nVoir [le deux](#deux).\n\n## Un {#un}\n\nIntro.\n\n### A `&` {#a}\n\n\
                  ### B {#b}\n\n### C {#c}\n\n### D {#d}\n\n#### E {#e}\n\n## 二 {#deux}\n\n\
                  ### F {#f}\n\nFin.\n";
    let page = with_locale("fr", || page_of(source, "fr"));
    let body = between(&page, "<main>\n", "</main>").unwrap();
    let expected = "\
<h1>M</h1>
<p>Voir <a href=\"#deux\">le deux</a>.</p>
<nav aria-labelledby=\"contents\">
<h2 id=\"contents\">Sommaire</h2>
<ul>
<li><a href=\"#un\">Un</a></li>
<li><a href=\"#deux\">二</a></li>
</ul>
</nav>
<h2 id=\"un\">Un</h2>
<p>Intro.</p>
<p>Dans ce chapitre\u{a0}:</p>
<ul>
<li><a href=\"#a\">A <code>&amp;</code></a></li>
<li><a href=\"#b\">B</a></li>
<li><a href=\"#c\">C</a></li>
<li><a href=\"#d\">D</a></li>
</ul>
<h3 id=\"a\">A <code>&amp;</code></h3>
<h3 id=\"b\">B</h3>
<h3 id=\"c\">C</h3>
<h3 id=\"d\">D</h3>
<h4 id=\"e\">E</h4>
<h2 id=\"deux\">二</h2>
<h3 id=\"f\">F</h3>
<p>Fin.</p>
";
    assert_eq!(body, expected);
}

#[test]
#[should_panic(expected = "the manual has an h2 without an id")]
fn a_heading_without_an_id_is_an_error() {
    page_of("# M\n\n## Un\n", "fr");
}

#[test]
fn each_language_of_the_interface_has_a_manual_in_its_language() {
    let mut interface: Vec<String> = languages().into_iter().map(|l| l.code).collect();
    let mut manuals: Vec<String> = codes().map(String::from).collect();
    interface.sort();
    manuals.sort();
    assert_eq!(manuals, interface);
    for code in codes() {
        let page = with_locale(code, || page(code));
        let lang = format!("<html lang=\"{}\">", code.replace('_', "-"));
        assert!(page.contains(&lang), "{code}");
        assert!(page.contains("<h1>"), "{code}: a title");
        assert!(page.contains("<table>"), "{code}: the shortcuts");
        assert!(
            [WINDOWS_SHORTCUTS, MAC_SHORTCUTS]
                .iter()
                .all(|mark| !page.contains(mark)),
            "{code}: the shortcuts' places filled"
        );
    }
}

/// The id a heading's line ends with.
fn own_id(line: &str) -> Option<&str> {
    between(line, " {#", "}").filter(|_| line.starts_with('#'))
}

/// The shape of a source: each heading's level and id, each list item, each paragraph, in order,
/// with where its links lead.
fn shape(source: &str) -> Vec<String> {
    source
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let kind = if line.starts_with('#') {
                let level = line.find(' ').unwrap_or_default();
                format!("h{level} {}", own_id(line).unwrap_or_default())
            } else if line.starts_with("- ") {
                "item".to_string()
            } else if line
                .split_once(". ")
                .is_some_and(|(n, _)| n.parse::<u8>().is_ok())
            {
                "numbered".to_string()
            } else {
                "paragraph".to_string()
            };
            // Another language may name them in another order within the sentence.
            let mut links: Vec<&str> = line
                .split("](")
                .skip(1)
                .filter_map(|link| link.split(')').next())
                .collect();
            links.sort_unstable();
            format!("{kind} {}", links.join(" "))
        })
        .collect()
}

/// The source of the manual in the language `code`.
fn source_of(code: &str) -> &'static str {
    let found = SOURCES.iter().find(|(c, _)| *c == code);
    found.expect("a manual").1
}

#[test]
fn each_translation_has_the_same_headings_lists_paragraphs_and_links() {
    let french = shape(source_of("fr"));
    for (code, source) in SOURCES {
        for line in source.lines().filter(|line| line.starts_with("##")) {
            assert!(own_id(line).is_some(), "{code}: no id after {line}");
        }
        assert_eq!(shape(source), french, "{code} and fr");
    }
}

#[test]
fn a_label_loses_its_mnemonic_mark_and_a_trailing_one_in_brackets() {
    assert_eq!(without_mnemonic("&Fichier"), "Fichier");
    assert_eq!(without_mnemonic("ファイル(&F)"), "ファイル");
    assert_eq!(without_mnemonic("更新を確認(&U)…"), "更新を確認…");
}

#[test]
fn a_language_without_a_manual_gets_the_english_one() {
    assert_eq!(file_name("fr"), "manual.fr.html");
    assert_eq!(file_name("xx"), "manual.en.html");
    assert_eq!(web_folder("pt_BR"), "pt-br");
}

/// The chapter on the Mac of the page `page`, known by the chord of the audio configuration, which
/// it alone gives outside the tables.
fn mac_chapter<'a>(page: &'a str, settings: &str) -> &'a str {
    page.split("<h2 ")
        .find(|chapter| !chapter.contains("<table>") && chapter.contains(settings))
        .expect("the Mac's chapter")
}

/// The Mac's chords that `chapter` writes by hand are the registry's. Outside the marked words, a
/// chord is not recognised: none is written there.
fn check_the_chords_by_hand(code: &str, chapter: &str, written: &[String]) {
    let modifiers: Vec<&str> = written
        .iter()
        .filter_map(|chord| chord.rsplit_once(" + "))
        .flat_map(|(modifiers, _)| modifiers.split(" + "))
        .collect();
    let mut outside = String::new();
    for (at, piece) in chapter.split("<strong>").enumerate() {
        let (marked, rest) = piece.split_once("</strong>").unwrap_or(("", piece));
        outside.push_str(if at == 0 { piece } else { rest });
        // The Fn key and VoiceOver's own keys belong to the system.
        if at == 0 || !marked.contains('+') || marked.starts_with("Fn") || marked.starts_with("VO")
        {
            continue;
        }
        assert!(
            written.iter().any(|chord| chord == marked)
                || marked.split(" + ").all(|key| modifiers.contains(&key)),
            "{code}: {marked:?} is no chord of the Mac"
        );
    }
    for chord in written {
        outside = outside.replace(chord.as_str(), "");
    }
    assert!(
        !outside.contains('+'),
        "{code}: a chord written by hand in the Mac's chapter"
    );
}

#[test]
fn the_mac_chapters_write_each_chord_as_the_application_writes_it_on_a_mac() {
    use crate::commands::CommandId;
    let registry = Registry::standard(languages().len(), Platform::Mac);
    let chord = |id| registry.get(id).chord.expect("the command's chord");
    for (code, source) in SOURCES {
        assert!(
            source.contains(MAC_MUTE_CHORD) && source.contains(MAC_SETTINGS_CHORD),
            "{code}: the places of the Mac's chords"
        );
    }
    each_page(|code, page| {
        let page = page.replace("&quot;", "\"");
        let settings = chord(CommandId::AudioSettings).written(Platform::Mac);
        let mute = chord(CommandId::EmergencyMute).written(Platform::Mac);
        assert!(
            page.split("<table>").next().unwrap().contains(&mute),
            "{code}: {mute}"
        );
        let mut written: Vec<String> = registry
            .commands()
            .iter()
            .flat_map(|c| c.chord.iter().chain(&c.aliases))
            .map(|chord| chord.written(Platform::Mac))
            .filter(|chord| chord.contains('+'))
            .collect();
        // A chord may end with another one's text.
        written.sort_by_key(|chord| std::cmp::Reverse(chord.len()));
        check_the_chords_by_hand(code, mac_chapter(&page, &settings), &written);
    });
}

#[test]
fn the_manual_gives_its_own_shortcut_in_its_tables_and_in_its_text() {
    each_page(|code, page| {
        let manual = without_mnemonic(&command_label(CommandId::Manual));
        for platform in PLATFORMS {
            let written = crate::chord::Chord::parse("Ctrl+F1")
                .unwrap()
                .written(platform);
            let row = rows(page, platform)
                .into_iter()
                .find(|(label, _)| *label == manual)
                .map(|(_, chords)| chords);
            assert_eq!(row, Some(written), "{code} {platform:?}");
        }
        let prose = page.split("<table>").next().unwrap();
        let chord = if code == "de" { "Strg+F1" } else { "Ctrl+F1" };
        assert!(
            prose.contains(chord),
            "{code}: {chord} is only in the tables"
        );
    });
}

/// The chapter that names each keyboard before saying where its keys are.
const KEYBOARDS: &str = "<h2 id=\"les-touches-qui-dependent-de-votre-clavier\">";

/// A key known by its place is not told by the letter beside it, which is another one on another
/// keyboard: only the chapter on the keyboards may, since it names the keyboard first.
#[test]
fn no_manual_tells_a_key_by_the_one_beside_it() {
    for (code, beside) in [
        ("en", vec!["to the right of"]),
        ("fr", vec!["à droite d"]),
        ("de", vec!["rechts vo"]),
        ("es", vec!["a la derecha de"]),
        ("it", vec!["a destra d"]),
        ("ja", vec!["のすぐ右", "の右 2"]),
        ("pt_BR", vec!["à direita d"]),
    ] {
        let mut page = with_locale(code, || page(code));
        let start = page.find(KEYBOARDS).expect("the chapter on the keyboards");
        let next = page[start + 1..].find("<h2 ").expect("the next chapter");
        page.replace_range(start..start + 1 + next, "");
        for words in beside {
            assert!(!page.contains(words), "{code}: {words}");
        }
    }
}

/// `written` as the manual and the catalogues both have it: a label without its mnemonic, its
/// ellipsis, the full stop or colon of the sentence, nor the link it holds.
fn bare(written: &str) -> String {
    let words = written
        .strip_prefix('[')
        .and_then(|link| link.split_once("]("))
        .map_or(written, |(words, _)| words);
    without_mnemonic(words)
        .replace('\u{a0}', " ")
        .trim_end_matches(['.', '…', ':', '。', '：', ' '])
        .to_string()
}

/// What `line` holds between two `mark`s.
fn marked<'a>(line: &'a str, mark: &str) -> impl Iterator<Item = String> + use<'a> {
    let pieces: Vec<&str> = line.split(mark).collect();
    assert!(pieces.len() % 2 == 1, "an open {mark}: {line}");
    pieces.into_iter().skip(1).step_by(2).map(bare)
}

/// Whether `label` is `text`, a text of the interface, with a number in its place if it takes a
/// value: "Tab 9" for "Tab {0}".
fn is_label(label: &str, text: &str) -> bool {
    match text.split_once("{0}") {
        None => label == text,
        Some((name, after)) => {
            !name.is_empty()
                && !after.contains('{')
                && label
                    .strip_prefix(name)
                    .and_then(|rest| rest.strip_suffix(after))
                    .is_some_and(|value| value.starts_with(|c: char| c.is_ascii_digit()))
        }
    }
}

/// The texts of the interface in the language `code`, by their English.
fn catalogue(code: &str) -> Vec<(String, String)> {
    let file = match code {
        "en" => "namplivi-core.pot".to_string(),
        _ => format!("{code}.po"),
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("po")
        .join(file);
    let document = patois_build::po::PoDocument::parse(&std::fs::read_to_string(path).unwrap());
    document
        .entries
        .into_iter()
        .filter(|entry| !entry.msgid.is_empty())
        .map(|entry| {
            let text = if code == "en" {
                bare(&entry.msgid)
            } else {
                bare(&entry.msgstr)
            };
            (entry.msgid, text)
        })
        .collect()
}

/// The French source writes a label of the interface `__Appliquer__`, and any other strong text
/// `**F5**`: each label it marks is one of the French catalogue, and the same line of each
/// translation has a strong text that is the same label in that language's catalogue.
#[test]
fn each_label_a_manual_cites_is_the_one_the_interface_shows() {
    let lines = |code: &str| -> Vec<&str> {
        let lines = source_of(code).lines();
        lines.filter(|line| !line.is_empty()).collect()
    };
    let french = catalogue("fr");
    let mut cited = 0;
    let mut problems = Vec::new();
    for code in codes() {
        let texts = catalogue(code);
        for (reference, line) in lines("fr").into_iter().zip(lines(code)) {
            // A translation may keep the mark or not: Markdown reads `__` as strong between
            // spaces only, which Japanese does not write.
            let line = line.replace("__", "**");
            let strong: Vec<String> = marked(&line, "**").collect();
            for label in marked(reference, "__") {
                cited += 1;
                let shown: Vec<&str> = french
                    .iter()
                    .filter(|(_, text)| is_label(&label, text))
                    .filter_map(|(english, _)| texts.iter().find(|(e, _)| e == english))
                    .map(|(_, text)| text.as_str())
                    .collect();
                if shown.is_empty() {
                    problems.push(format!("fr: the interface has no {label:?}"));
                } else if !shown
                    .iter()
                    .any(|text| strong.iter().any(|written| is_label(written, text)))
                {
                    problems.push(format!("{code}: {label:?} is {shown:?}, not in: {line}"));
                }
            }
        }
        with_locale(code, || {
            assert!(!page(code).contains("__"), "{code}");
        });
    }
    assert!(cited > 0, "no label is marked in the French source");
    problems.sort();
    problems.dedup();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_manual_that_cannot_be_written_gives_the_system_words_without_their_code() {
    with_locale("fr", || {
        assert_eq!(
            not_opened_text("Accès refusé. (os error 5)"),
            "Le manuel ne s’est pas ouvert : Accès refusé."
        );
        assert_eq!(
            not_opened_text(&t("your web browser did not start.")),
            format!(
                "Le manuel ne s’est pas ouvert : {}",
                t("your web browser did not start.")
            )
        );
    });
}
