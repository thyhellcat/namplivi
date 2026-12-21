#!/usr/bin/env python
"""Writes the names of the signs a keyboard key can carry, in each language of the application:
`crates/namplivi-core/src/text/sign_names.rs`, and the licence they come under.

  python -I -X utf8 scripts/sign_names.py

The names are Unicode's: the one a screen reader says for a character (`type="tts"`) in the
annotations of the release of CLDR that `RELEASE` names. They are never written by hand: another
release is another `RELEASE`, a language the application gains is a line of `LANGUAGES`, then this
tool runs again, then `scripts/licences.py` on each system.

The files are read from Unicode's repository. The tool refuses to write when a language lacks the
name of a sign another one names. A sign CLDR names in no language is left out: the application
shows it as it is, as it does an accented letter.
"""

import os
import sys
import urllib.request
import xml.etree.ElementTree as ElementTree

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RELEASE = "49"
SOURCE = f"https://raw.githubusercontent.com/unicode-org/cldr/release-{RELEASE}/"
TABLE = os.path.join(ROOT, "crates", "namplivi-core", "src", "text", "sign_names.rs")
LICENCE = os.path.join(ROOT, "scripts", "licences", f"cldr-{RELEASE}", "LICENSE")

# Each language of the application by its catalogue's code, and CLDR's file: its "pt" is Brazil's.
LANGUAGES = (
    ("de", "de"),
    ("en", "en"),
    ("es", "es"),
    ("fr", "fr"),
    ("it", "it"),
    ("ja", "ja"),
    ("pt_BR", "pt"),
)
# Basic Latin and Latin-1, then what other layouts of Apple's put on the keys the application knows
# by their place.
SIGNS = [chr(code) for code in range(0x21, 0x100)] + list("؛’€₹、「」【】")

HEAD = f"""//! The names of the signs a keyboard key can carry, in each language of the application, from
//! Unicode CLDR {RELEASE}. Written by `scripts/sign_names.py`, never by hand: it says how to run it again.

"""

# What CLDR writes for a name it takes from another language.
INHERITED = "↑↑↑"


def fetch(relative):
    with urllib.request.urlopen(SOURCE + relative, timeout=60) as answer:
        return answer.read()


def names(annotations):
    """The name of each sign of `SIGNS` that the file `annotations` names."""
    found = {}
    for one in ElementTree.fromstring(annotations).iter("annotation"):
        name = (one.text or "").strip()
        if one.get("type") == "tts" and one.get("cp") in SIGNS and name not in ("", INHERITED):
            found[one.get("cp")] = name
    return found


def table(by_language):
    """The Rust source of the names `by_language` gives: {code: {sign: name}}."""
    named = [sign for sign in SIGNS if any(sign in found for found in by_language.values())]
    for code, found in by_language.items():
        missing = [sign for sign in named if sign not in found]
        if missing:
            raise SystemExit(f"{code} has no name for {' '.join(missing)}")
    lines = [
        HEAD,
        f"pub const SIGN_NAMES: [(&str, [(char, &str); {len(named)}]); {len(by_language)}] = [\n",
    ]
    for code, found in by_language.items():
        lines.append(f'    (\n        "{code}",\n        [\n')
        for sign in named:
            quoted = "\\" + sign if sign in "\\'" else sign
            name = found[sign].replace("\\", "\\\\").replace('"', '\\"')
            lines.append(f"            ('{quoted}', \"{name}\"),\n")
        lines.append("        ],\n    ),\n")
    lines.append("];\n")
    return "".join(lines)


def write(path, content):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(content)


def main():
    by_language = {code: names(fetch(f"common/annotations/{file}.xml")) for code, file in LANGUAGES}
    content = table(by_language).encode("utf-8")
    licence = fetch("LICENSE")
    write(TABLE, content)
    write(LICENCE, licence)


if __name__ == "__main__":
    sys.exit(main())
