#!/usr/bin/env python3
"""Writes THIRD-PARTY-NOTICES.txt: what Wibble.app is built with and under
which licence, with the licence texts. scripts/bundle.sh copies the file
into the app, and Settings > General > About > Licences lists its
components (the app reads the COMPONENTS part of the file it was built
with).

What it lists:
  - the Rust crates linked into the binary: the normal dependencies of the
    package for aarch64-apple-darwin, from `cargo metadata --offline` (the
    lockfile and the registry sources cargo already fetched), each with the
    licence file it ships;
  - the Rust standard library;
  - the fonts in assets/fonts, each with its OFL text beside it;
  - Sparkle, from packaging/licenses/Sparkle.txt (a copy of the LICENSE of
    the release scripts/sparkle.sh pins; checked against vendor/sparkle
    when it is fetched).

Where a crate offers a choice, Wibble takes MIT. A licence this script
does not know stops it: a new dependency is looked at before it ships.

Usage: scripts/notices.py [--check]
  --check  writes nothing: exit 1 if the file is not what would be written.
Offline; needs the crates' sources (any `cargo build` fetched them).
"""

import json
import os
import re
import subprocess
import sys
import textwrap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "THIRD-PARTY-NOTICES.txt")
TARGET = "aarch64-apple-darwin"
RULE = "-" * 72

# The MIT permission notice, for a crate that ships no licence file of its
# own (its manifest names the licence, its authors hold the copyright).
MIT = """Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
"""


def fail(why):
    sys.exit(f"notices.py: {why}")


def squeeze(text):
    return " ".join(text.split())


def read(path):
    with open(path, encoding="utf-8") as file:
        # No trailing blanks, one newline at the end, no form feed.
        lines = [line.rstrip().replace("\f", "") for line in file.read().splitlines()]
    while lines and not lines[-1]:
        lines.pop()
    while lines and not lines[0]:
        lines.pop(0)
    return "\n".join(lines) + "\n"


def first_file(folder, names):
    for name in names:
        path = os.path.join(folder, name)
        if os.path.isfile(path):
            return path
    return None


def linked_crates():
    """The packages linked into the binary, the root left out."""
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--offline", "--filter-platform", TARGET],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    meta = json.loads(out)
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = meta["resolve"]["root"]
    seen, stack = set(), [root]
    while stack:
        at = stack.pop()
        if at in seen:
            continue
        seen.add(at)
        for dep in nodes[at]["deps"]:
            # Normal dependencies only: a build or a dev one is not shipped.
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    seen.discard(root)
    crates = [packages[i] for i in seen]
    crates.sort(key=lambda p: (p["name"], [int(x) for x in re.findall(r"\d+", p["version"])]))
    return crates


def licence_of(crate):
    """(the licences taken, [(licence, text or None)]) for one crate."""
    expression = crate["license"] or fail(f"{crate['name']} names no licence")
    folder = os.path.dirname(crate["manifest_path"])
    if not os.path.isdir(folder):
        fail(f"the sources of {crate['name']} are not fetched: run cargo build once")
    # "A AND B": all of them; inside each, "X OR Y": one, MIT first.
    taken = []
    for part in re.split(r"\s+AND\s+", expression):
        choices = re.split(r"\s+OR\s+|/", part.strip("() "))
        choices = [c.strip("() ") for c in choices]
        for known in ("MIT", "Zlib", "Unicode-3.0"):
            if known in choices:
                taken.append(known)
                break
        else:
            fail(f"{crate['name']} {crate['version']} is under {expression}: not a licence this script knows")
    alone = len(taken) == 1 and re.fullmatch(r"[\w.-]+", expression) is not None
    texts = []
    for licence in taken:
        names = {
            "MIT": ["LICENSE-MIT", "LICENSE-MIT.md", "LICENSE-MIT.txt"],
            "Zlib": ["LICENSE-ZLIB", "LICENSE-ZLIB.md", "LICENSE-ZLIB.txt"],
            "Unicode-3.0": ["LICENSE-UNICODE"],
        }[licence]
        if alone:
            names += ["LICENSE", "LICENSE.md", "LICENSE.txt"]
        path = first_file(folder, names)
        if path is None and licence != "MIT":
            fail(f"{crate['name']} {crate['version']} ships no {licence} text")
        texts.append((licence, read(path) if path else None))
    return taken, texts


def fonts():
    """(name, the first line of its OFL file, the file's text) per font."""
    folder = os.path.join(ROOT, "assets", "fonts")
    faces = sorted(f for f in os.listdir(folder) if f.endswith(".ttf"))
    found = []
    for face in faces:
        stem = face.split("-")[0]
        path = os.path.join(folder, f"OFL-{stem}.txt")
        if not os.path.isfile(path):
            fail(f"assets/fonts/{face} has no OFL-{stem}.txt beside it")
        text = read(path)
        if "SIL OPEN FONT LICENSE Version 1.1" not in text:
            fail(f"assets/fonts/OFL-{stem}.txt is not the OFL 1.1")
        name = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", stem)
        found.append((name, text.splitlines()[0], text))
    return found


def sparkle():
    """(version, the licence text) of the Sparkle embedded."""
    script = open(os.path.join(ROOT, "scripts", "sparkle.sh"), encoding="utf-8").read()
    version = re.search(r'^version="([^"]+)"', script, re.M)
    if version is None:
        fail("no version in scripts/sparkle.sh")
    version = version.group(1)
    kept = os.path.join(ROOT, "packaging", "licenses", "Sparkle.txt")
    text = read(kept)
    fetched = os.path.join(ROOT, "vendor", "sparkle", version, "LICENSE")
    if os.path.isfile(fetched) and read(fetched) != text:
        fail(
            f"packaging/licenses/Sparkle.txt is not the LICENSE of Sparkle {version}: "
            f"copy vendor/sparkle/{version}/LICENSE over it"
        )
    return version, text


def toolchain():
    text = open(os.path.join(ROOT, "rust-toolchain.toml"), encoding="utf-8").read()
    found = re.search(r'^channel = "([^"]+)"', text, re.M)
    return found.group(1) if found else fail("no channel in rust-toolchain.toml")


def compose():
    crates = linked_crates()
    if not crates:
        fail("cargo metadata lists no dependency")
    faces = fonts()
    sparkle_version, sparkle_text = sparkle()
    rust = toolchain()

    index = []  # the COMPONENTS part
    texts = []  # the LICENCE TEXTS part

    index.append(f"Fonts ({len(faces)})")
    for name, holder, _ in faces:
        index.append(f"  {name} | SIL Open Font License 1.1 | {holder}")
    index.append("")
    index.append("Updates (1)")
    index.append(
        f"  Sparkle {sparkle_version} | MIT, and the licences of what it embeds"
        " | https://sparkle-project.org"
    )
    index.append("")
    index.append(f"Rust ({len(crates) + 1})")
    index.append(
        f"  The Rust standard library {rust} | MIT | https://github.com/rust-lang/rust"
    )

    # Identical texts are printed once, under every crate that ships them.
    by_text = {}
    bare = []  # crates under MIT that ship no licence file
    for crate in crates:
        taken, found = licence_of(crate)
        label = f"{crate['name']} {crate['version']}"
        where = crate.get("repository") or crate.get("homepage") or "https://crates.io/crates/" + crate["name"]
        index.append(f"  {label} | {' and '.join(taken)} | {where}")
        for licence, text in found:
            if text is None:
                authors = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in crate["authors"])
                bare.append((label, authors or "its contributors", where))
            else:
                by_text.setdefault((licence, text), []).append(label)

    for name, _, text in faces:
        texts.append((f"{name} (font)", "SIL Open Font License 1.1", text))
    texts.append((f"Sparkle {sparkle_version}", "MIT, and the licences of what it embeds", sparkle_text))

    mit_checked = False
    for (licence, text), labels in sorted(by_text.items(), key=lambda item: item[1]):
        if licence == "MIT" and squeeze(MIT) in squeeze(text):
            mit_checked = True
        texts.append((", ".join(labels), licence, text))
    if not mit_checked:
        fail("no crate ships the MIT text this script carries: check it word for word")
    notice = [
        "The Rust standard library and the crates below ship no licence file of",
        "their own; their manifests name the MIT licence, which reads:",
        "",
        f"The Rust standard library {rust}",
        "  Copyright (c) The Rust Project Contributors",
        "  https://github.com/rust-lang/rust",
    ]
    for label, authors, where in bare:
        notice += [label, f"  Copyright (c) {authors}", f"  {where}"]
    notice += ["", MIT.rstrip()]
    texts.append(
        (
            "The Rust standard library, " + ", ".join(label for label, _, _ in bare),
            "MIT",
            "\n".join(notice) + "\n",
        )
    )

    lines = [
        "Wibble: third-party notices",
        "===========================",
        "",
        "Wibble's own code is under the MIT licence (LICENSE). Its creatures, their",
        "voices and its name are not: all rights reserved (ASSETS-LICENSE.md).",
        "",
        "This file lists what else is inside Wibble.app, and under which licence:",
        "the fonts its windows are set in, the update framework, and the Rust",
        "crates linked into its binary. The licence texts follow the list.",
        "",
        "Written by scripts/notices.py from Cargo.lock, assets/fonts and",
        "packaging/licenses: change those, never this file.",
        "",
        "COMPONENTS",
        RULE,
        "",
    ]
    lines += index
    lines += ["", "LICENCE TEXTS", RULE]
    for what, licence, text in texts:
        lines += ["", RULE, *textwrap.wrap(what, 72), f"Licence: {licence}", RULE, ""]
        lines.append(text.rstrip("\n"))
    return "\n".join(lines) + "\n"


def main():
    args = sys.argv[1:]
    if args not in ([], ["--check"]):
        print(__doc__.strip(), file=sys.stderr)
        sys.exit(2)
    text = compose()
    if args:
        try:
            now = open(OUT, encoding="utf-8").read()
        except FileNotFoundError:
            now = ""
        if now != text:
            fail("THIRD-PARTY-NOTICES.txt is out of date: run scripts/notices.py")
        return
    with open(OUT, "w", encoding="utf-8") as file:
        file.write(text)
    print(OUT)


if __name__ == "__main__":
    main()
