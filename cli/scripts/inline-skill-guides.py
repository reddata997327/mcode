#!/usr/bin/env python3
"""Fold each skill's instructions into its `skill.rs` and delete the `.md`.

The tree is one file per skill now:

    mcode/skills/<name>/skill.rs

The former `skill.md` / `SKILL.md` becomes `pub const GUIDE`, the executable half becomes the ops.
Nothing is lost: the guide text is byte-identical to the old body (frontmatter stripped), and the
`guide` op reads the constant instead of a file. `skills/SKILL.md` stays: it is the index page
(`index: true`), not a skill.

Usage:
    scripts/inline-skill-guides.py [--dry] [--keep-md]
"""

import argparse
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKILLS = os.path.join(ROOT, "mcode", "skills")

# The generated `fn guide` in every imported skill.rs: it read skill.md and stripped the frontmatter.
GENERATED_GUIDE = re.compile(
    r"fn guide\(args: &Args\) -> Result<String, String> \{\n.*?\n\}\n",
    re.S,
)

CONST = '''

/// The instructions for this skill: the former `skill.md` / `SKILL.md`, embedded. `guide` returns it.
pub const GUIDE: &str = {text};
'''


def rust_str(text):
    """A Rust string literal. Format/control codepoints are escaped: rustc rejects literals that carry
    bidi overrides, and a source file must not render differently from what it contains."""
    import unicodedata

    out = []
    for ch in text:
        cp = ord(ch)
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\t":
            out.append("\\t")
        elif ch == "\r":
            out.append("\\r")
        elif cp < 0x20 or unicodedata.category(ch) in ("Cf", "Cc", "Co", "Cs", "Zl", "Zp"):
            out.append("\\u{%x}" % cp)
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def body_of(text):
    """The part of a skill page that is instructions: everything after the frontmatter."""
    text = text.lstrip("\ufeff")
    if not text.startswith("---"):
        return text.strip()
    end = text.find("\n---", 3)
    if end == -1:
        return text.strip()
    return text[end + 4 :].lstrip("\n").strip()


def walk_skills():
    """`skills/<skill>` and `skills/<category>/<skill>`; a category is any folder without skill.rs."""
    for entry in sorted(os.listdir(SKILLS)):
        folder = os.path.join(SKILLS, entry)
        if not os.path.isdir(folder) or entry in ("scripts", "references", "assets"):
            continue
        if os.path.isfile(os.path.join(folder, "skill.rs")):
            yield entry, folder
            for child in sorted(os.listdir(folder)):
                candidate = os.path.join(folder, child)
                if os.path.isfile(os.path.join(candidate, "skill.rs")):
                    yield f"{entry}/{child}", candidate
            continue
        for child in sorted(os.listdir(folder)):
            candidate = os.path.join(folder, child)
            if os.path.isfile(os.path.join(candidate, "skill.rs")):
                yield child, candidate
                for phase in sorted(os.listdir(candidate)):
                    nested = os.path.join(candidate, phase)
                    if os.path.isfile(os.path.join(nested, "skill.rs")):
                        yield f"{child}/{phase}", nested


def guide_source(path):
    for name in ("skill.md", "SKILL.md"):
        candidate = os.path.join(path, name)
        if os.path.isfile(candidate):
            with open(candidate, encoding="utf-8", errors="replace") as handle:
                return candidate, body_of(handle.read())
    return None, None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--dry", action="store_true", help="report what would change")
    parser.add_argument("--keep-md", action="store_true", help="do not delete the .md files")
    args = parser.parse_args()

    inlined = skipped = removed = 0
    for folder, path in walk_skills():
        source = os.path.join(path, "skill.rs")
        with open(source, encoding="utf-8", errors="replace") as handle:
            rs = handle.read()
        if "pub const GUIDE" in rs:
            skipped += 1
            continue
        md, body = guide_source(path)
        if md is None:
            print(f"no instructions for {folder}", file=sys.stderr)
            continue
        const = CONST.format(text=rust_str(body))
        if "@generated" in rs[:400]:
            rs, count = GENERATED_GUIDE.subn(
                "fn guide(_args: &Args) -> Result<String, String> {\n    Ok(GUIDE.to_string())\n}\n",
                rs,
            )
            if count != 1:
                print(f"{folder}: unexpected generated guide fn", file=sys.stderr)
                continue
        rs = rs.rstrip() + "\n" + const
        if not args.dry:
            with open(source, "w", encoding="utf-8") as handle:
                handle.write(rs)
            if not args.keep_md:
                os.remove(md)
                removed += 1
        inlined += 1

    print(f"inlined {inlined}, already had GUIDE {skipped}, md removed {removed}")
    if args.dry:
        print("dry run: nothing written")


if __name__ == "__main__":
    main()
