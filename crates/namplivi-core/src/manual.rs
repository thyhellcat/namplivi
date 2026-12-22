//! The user's manual: one HTML page per language, written from `manual/<code>.md` with the table of
//! the shortcuts made from the command registry. Help > Manual writes the page of the interface's
//! language, and the release's workflow publishes the same pages through `namplivi-manual`: both
//! call [`page`], so the page read online is the page the application opens.
//!
//! A heading carries its id in the source, `## Ouvrir une chaîne {#ouvrir-une-chaine}`, and a link
//! names it, `[...](#ouvrir-une-chaine)`. The ids are the same in every language: a translation
//! keeps them and the links' targets as they are, and translates only the words. The page adds the
//! contents lists: one of the chapters, and one at the head of each long chapter or section.
//!
//! The French source writes a label of the interface `__Appliquer__` and any other strong text
//! `**F5**`, which look the same on the page: a test holds each of these labels, and its translation
//! in the other manuals, to the catalogues.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::commands::{Command, CommandId, Menu, Registry};
use crate::platform::Platform;
use crate::text::{command_label, fill, languages, menu_title, system_words, t, without_mnemonic};

/// Where the table of Windows' shortcuts goes, on every page, the one opened on a Mac included.
const WINDOWS_SHORTCUTS: &str = "<!-- shortcuts-windows -->";

/// Where the table of the Mac's shortcuts goes, on every page: the published manual names the keys
/// of Windows everywhere else.
const MAC_SHORTCUTS: &str = "<!-- shortcuts-mac -->";

/// Where a sentence of the Mac's chapters names the chord of the audio configuration: written
/// from the registry, as the application writes it on a Mac.
const MAC_SETTINGS_CHORD: &str = "<!-- settings-chord-mac -->";

/// Where the emergency mute's chapter names its chord on a Mac, which takes Control rather than
/// Command: written from the registry, as the application writes it on a Mac.
const MAC_MUTE_CHORD: &str = "<!-- mute-chord-mac -->";

/// From this many headings under it, a chapter or a section starts with the list of them.
const LISTED_FROM: usize = 4;

const STYLE: &str = "
:root{color-scheme:light dark;--text:#1b1b1b;--back:#fdfdfc;--soft:#f1f1ee;--line:#8a8a85;--link:#0b57a4}
@media (prefers-color-scheme:dark){:root{--text:#e8e8e4;--back:#1a1a1a;--soft:#2a2a2a;--line:#8a8a85;--link:#8ec1ff}}
body{margin:0;background:var(--back);color:var(--text);font:1.06rem/1.6 system-ui,'Segoe UI',sans-serif}
main{max-width:46rem;margin:0 auto;padding:1.5rem 1.2rem 4rem}
h1{font-size:2.1rem;line-height:1.2}
h2{font-size:1.6rem;line-height:1.25;margin-top:3.2rem;padding-top:1.2rem;border-top:1px solid var(--line)}
h3{font-size:1.25rem;line-height:1.3;margin-top:2.2rem}
h4{font-size:1.06rem;margin:1.6rem 0 .4rem}
p,ul,ol{margin:.7rem 0}li{margin:.3rem 0}
a{color:var(--link)}a:focus-visible{outline:3px solid var(--link);outline-offset:2px}
code{font-family:Consolas,Menlo,monospace;font-size:.93em;background:var(--soft);padding:.1em .3em;overflow-wrap:anywhere}
nav{background:var(--soft);padding:.2rem 1.2rem 1rem;margin:2rem 0}
nav h2{border:0;margin-top:0;padding-top:1rem}
table{border-collapse:collapse;width:100%;margin:.8rem 0}
th,td{border:1px solid var(--line);padding:.4rem .6rem;text-align:left;vertical-align:top}th{background:var(--soft)}
@media print{body{background:white;color:black}h2,h3,h4{break-after:avoid}}
";

/// Each language's source, by the code `text::languages` gives it.
const SOURCES: [(&str, &str); 7] = [
    ("en", include_str!("../manual/en.md")),
    ("fr", include_str!("../manual/fr.md")),
    ("de", include_str!("../manual/de.md")),
    ("es", include_str!("../manual/es.md")),
    ("it", include_str!("../manual/it.md")),
    ("ja", include_str!("../manual/ja.md")),
    ("pt_BR", include_str!("../manual/pt_BR.md")),
];

/// The languages that have a manual, by their codes.
pub fn codes() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().map(|(code, _)| *code)
}

/// The code of the manual for the interface language `code`: its own, or English's.
pub fn code_for(code: &str) -> &'static str {
    codes().find(|c| *c == code).unwrap_or("en")
}

/// What is said when the manual did not open: `reason` is a sentence, or the system's error in full.
pub fn not_opened_text(reason: &str) -> String {
    fill(&t("The manual did not open: {0}"), &[&system_words(reason)])
}

/// The name of the manual's file for the language `code`, in the data folder.
pub fn file_name(code: &str) -> String {
    format!("manual.{}.html", code_for(code))
}

/// The folder of the manual in the language `code` on the web, below the site's address.
pub fn web_folder(code: &str) -> String {
    code_for(code).replace('_', "-").to_lowercase()
}

/// The site's first page: each language's manual, named in that language.
pub fn index() -> String {
    let mut html = String::from(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Namplivi</title>\n</head>\n<body>\n<main>\n<h1>Namplivi</h1>\n<ul>\n",
    );
    for code in codes() {
        html.push_str(&format!(
            "<li><a href=\"{}/\" lang=\"{}\">{}</a></li>\n",
            web_folder(code),
            code.replace('_', "-"),
            escape(&crate::text::language_name(code)),
        ));
    }
    html.push_str("</ul>\n</main>\n</body>\n</html>\n");
    html
}

/// The manual in the language `code`, a whole HTML page. Its shortcut tables and the words it adds
/// to the source are read in the interface's language: the caller has switched the interface to `code` first.
/// The page is the same on both systems: it gives the keys of each.
pub fn page(code: &str) -> String {
    let code = code_for(code);
    let source = SOURCES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, source)| *source)
        .unwrap_or_default();
    page_of(source, code)
}

/// The page [`page`] makes, from the text `source` of the language `code`.
fn page_of(source: &str, code: &str) -> String {
    let title = source
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or("Namplivi");
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n");
    html.push_str(&format!("<html lang=\"{}\">\n", code.replace('_', "-")));
    html.push_str("<head>\n<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str(&format!("<title>{}</title>\n", escape(title)));
    html.push_str(&format!("<style>{STYLE}</style>\n"));
    html.push_str("</head>\n<body>\n<main>\n");
    html.push_str(&body(source));
    html.push_str("</main>\n</body>\n</html>\n");
    html
}

/// A heading of the page below its title.
struct Heading {
    level: HeadingLevel,
    id: String,
    /// Its text, as HTML.
    text: String,
    /// Where it starts in the page's body.
    at: usize,
}

/// The body being written, and the headings it has so far.
#[derive(Default)]
struct Body {
    html: String,
    headings: Vec<Heading>,
}

impl Body {
    /// Opens a heading, which must have an `id`, except the title of the page: nothing leads to it.
    fn open_heading(&mut self, level: HeadingLevel, id: Option<&str>) {
        let at = self.html.len();
        if level == HeadingLevel::H1 {
            self.html.push_str("<h1>");
            return;
        }
        let id = id.unwrap_or_else(|| panic!("the manual has an {level} without an id"));
        self.html
            .push_str(&format!("<{level} id=\"{}\">", escape(id)));
        self.headings.push(Heading {
            level,
            id: id.to_string(),
            text: String::new(),
            at,
        });
    }

    fn close_heading(&mut self, level: HeadingLevel) {
        if level != HeadingLevel::H1
            && let Some(heading) = self.headings.last_mut()
        {
            let opened = &self.html[heading.at..];
            let text = opened.find('>').map_or("", |tag| &opened[tag + 1..]);
            heading.text = text.to_string();
        }
        self.html.push_str(&format!("</{level}>\n"));
    }

    /// The headings one level below the heading `of`, up to the next one of its own level.
    fn below(&self, of: usize) -> Vec<&Heading> {
        let level = self.headings[of].level;
        self.headings[of + 1..]
            .iter()
            .take_while(|h| h.level > level)
            .filter(|h| h.level as usize == level as usize + 1)
            .collect()
    }

    /// The body with its contents list before the first chapter, and with the list of what they
    /// hold in the long chapters and sections, after their introduction.
    fn with_contents(self) -> String {
        let mut added: Vec<(usize, String)> = Vec::new();
        let chapters: Vec<&Heading> = self
            .headings
            .iter()
            .filter(|h| h.level == HeadingLevel::H2)
            .collect();
        if let Some(first) = chapters.first() {
            // TRANSLATORS: The title of the manual's table of contents.
            let title = t("Contents");
            added.push((
                first.at,
                format!(
                    "<nav aria-labelledby=\"contents\">\n<h2 id=\"contents\">{}</h2>\n{}</nav>\n",
                    escape(&title),
                    links(&chapters)
                ),
            ));
        }
        for (of, heading) in self.headings.iter().enumerate() {
            let words = match heading.level {
                // TRANSLATORS: In the manual, before the list of a chapter's sections.
                HeadingLevel::H2 => t("In this chapter:"),
                // TRANSLATORS: In the manual, before the list of what a section of it holds.
                HeadingLevel::H3 => t("In this section:"),
                _ => continue,
            };
            let below = self.below(of);
            if below.len() >= LISTED_FROM {
                added.push((
                    below[0].at,
                    format!("<p>{}</p>\n{}", escape(&words), links(&below)),
                ));
            }
        }
        added.sort_by_key(|(at, _)| *at);
        let mut html = self.html;
        for (at, list) in added.iter().rev() {
            html.insert_str(*at, list);
        }
        html
    }
}

fn links(headings: &[&Heading]) -> String {
    let items: String = headings
        .iter()
        .map(|h| format!("<li><a href=\"#{}\">{}</a></li>\n", escape(&h.id), h.text))
        .collect();
    format!("<ul>\n{items}</ul>\n")
}

/// The Markdown of `source` as HTML, with its contents lists. Only what the manuals use: headings,
/// paragraphs, lists, links, inline code, emphasis, the shortcuts' places and the Mac's chords.
fn body(source: &str) -> String {
    let mut body = Body::default();
    for event in Parser::new_ext(source, Options::ENABLE_HEADING_ATTRIBUTES) {
        let html = &mut body.html;
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, id, .. } => body.open_heading(level, id.as_deref()),
                Tag::Paragraph => html.push_str("<p>"),
                Tag::List(Some(1)) => html.push_str("<ol>\n"),
                Tag::List(Some(start)) => html.push_str(&format!("<ol start=\"{start}\">\n")),
                Tag::List(None) => html.push_str("<ul>\n"),
                Tag::Item => html.push_str("<li>"),
                Tag::Emphasis => html.push_str("<em>"),
                Tag::Strong => html.push_str("<strong>"),
                Tag::Link { dest_url, .. } => {
                    html.push_str(&format!("<a href=\"{}\">", escape(&dest_url)));
                }
                // Holds the shortcuts' place, written below.
                Tag::HtmlBlock => {}
                other => panic!("the manual uses {other:?}, which it does not write"),
            },
            Event::End(tag) => match tag {
                TagEnd::HtmlBlock => {}
                TagEnd::Heading(level) => body.close_heading(level),
                TagEnd::Paragraph => html.push_str("</p>\n"),
                TagEnd::List(true) => html.push_str("</ol>\n"),
                TagEnd::List(false) => html.push_str("</ul>\n"),
                TagEnd::Item => html.push_str("</li>\n"),
                TagEnd::Emphasis => html.push_str("</em>"),
                TagEnd::Strong => html.push_str("</strong>"),
                TagEnd::Link => html.push_str("</a>"),
                other => panic!("the manual uses {other:?}, which it does not write"),
            },
            Event::Text(text) => html.push_str(&escape(&text)),
            Event::Code(code) => html.push_str(&format!("<code>{}</code>", escape(&code))),
            Event::SoftBreak => html.push('\n'),
            Event::HardBreak => html.push_str("<br>\n"),
            Event::Html(block) if block.trim() == WINDOWS_SHORTCUTS => {
                shortcuts(Platform::Windows, &mut body);
            }
            Event::Html(block) if block.trim() == MAC_SHORTCUTS => {
                shortcuts(Platform::Mac, &mut body)
            }
            Event::InlineHtml(mark) if mark.trim() == MAC_SETTINGS_CHORD => {
                html.push_str(&escape(&mac_chord(CommandId::AudioSettings)));
            }
            Event::InlineHtml(mark) if mark.trim() == MAC_MUTE_CHORD => {
                html.push_str(&escape(&mac_chord(CommandId::EmergencyMute)));
            }
            other => panic!("the manual uses {other:?}, which it does not write"),
        }
    }
    body.with_contents()
}

/// The tables of the shortcuts: one per menu of the menu bar, in its order, then one for the
/// commands outside it; in each, every command that has a chord, with its chords. Each heading
/// names the system whose keys its table gives.
fn shortcuts(platform: Platform, body: &mut Body) {
    let system = match platform {
        Platform::Windows => "Windows",
        Platform::Mac => "Mac",
    };
    let chapter = body
        .headings
        .iter()
        .rfind(|h| h.level == HeadingLevel::H2)
        .map_or_else(|| "shortcuts".to_string(), |h| h.id.clone());
    let registry = Registry::standard(languages().len(), platform);
    for menu in Menu::ALL.into_iter().map(Some).chain([None]) {
        let commands = registry.commands().iter().filter(|c| c.menu == menu);
        let rows = rows(commands, platform);
        if rows.is_empty() {
            continue;
        }
        let (place, title) = match menu {
            Some(menu) => {
                // TRANSLATORS: Above a table of shortcuts, in the manual: {0} is a menu's name,
                // {1} is Windows or Mac.
                let title = t("{0} menu, {1}");
                (
                    format!("{menu:?}").to_lowercase(),
                    fill(&title, &[&without_mnemonic(&menu_title(menu)), system]),
                )
            }
            None => (
                "outside".to_string(),
                fill(&t("{0}, {1}"), &[&t("Outside the menus"), system]),
            ),
        };
        body.open_heading(HeadingLevel::H3, Some(&format!("{chapter}-{place}")));
        body.html.push_str(&escape(&title));
        body.close_heading(HeadingLevel::H3);
        body.html.push_str(&format!(
            "<table>\n<thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead>\n<tbody>\n",
            escape(&t("Command")),
            escape(&t("Shortcut")),
        ));
        for (label, chords) in rows {
            body.html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td></tr>\n",
                escape(&label),
                escape(&chords)
            ));
        }
        body.html.push_str("</tbody>\n</table>\n");
    }
}

/// The table's rows for `commands`: each label and its chords. The commands that go to a tab by its
/// number share one row, from the first to the last.
fn rows<'a>(
    commands: impl Iterator<Item = &'a Command>,
    platform: Platform,
) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut tabs: Option<(usize, (String, String))> = None;
    for command in commands {
        let Some(chords) = chords(command, platform) else {
            continue;
        };
        let row = (without_mnemonic(&command_label(command.id)), chords);
        if matches!(command.id, CommandId::GoToTab(_)) {
            if let Some((at, first)) = &tabs {
                // TRANSLATORS: A run, in the manual's table of shortcuts: "Tab 1 to Tab 9",
                // "Ctrl+1 to Ctrl+9".
                let run = t("{0} to {1}");
                rows[*at] = (
                    fill(&run, &[&first.0, &row.0]),
                    fill(&run, &[&first.1, &row.1]),
                );
                continue;
            }
            tabs = Some((rows.len(), row.clone()));
        }
        rows.push(row);
    }
    rows
}

/// The chord of `command` on a Mac, in the interface's language.
fn mac_chord(command: CommandId) -> String {
    Registry::standard(languages().len(), Platform::Mac)
        .get(command)
        .chord
        .expect("a command the manual names by its Mac chord has one")
        .written(Platform::Mac)
}

/// A command's chords as the table writes them, or `None` when it has none.
fn chords(command: &Command, platform: Platform) -> Option<String> {
    let everywhere = |chord: crate::chord::Chord| {
        fill(
            &t("{0}, also outside the window"),
            &[&chord.written(platform)],
        )
    };
    let mut written: Vec<String> = Vec::new();
    if let Some(chord) = command.chord {
        written.push(if command.system == Some(chord) {
            everywhere(chord)
        } else {
            chord.written(platform)
        });
    }
    written.extend(command.aliases.iter().map(|alias| alias.written(platform)));
    if let Some(system) = command.other_system_chord() {
        written.push(everywhere(system));
    }
    (!written.is_empty()).then(|| written.join(" / "))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
