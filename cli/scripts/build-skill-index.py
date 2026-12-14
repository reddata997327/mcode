#!/usr/bin/env python3
"""Regenerate `mcode/skills/SKILL.md`, the table of contents for the skill tree.

Every skill is `skills/<name>/skill.rs` (operations + `GUIDE`). This index lists the hand-written
ones with what they do, and reports the imported collection as a count: listing 3,900 names in a
filesystem page is noise, and `skill list` is the live view.
"""

import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKILLS = os.path.join(ROOT, "mcode", "skills")


def field(text, key):
    match = re.search(rf'^\s*{key}:\s*"((?:[^"\\]|\\.)*)"', text, re.M)
    return match.group(1).replace('\\"', '"').replace("\\n", " ") if match else ""


def walk_skills():
    """`skills/<skill>`, `skills/<category>/<skill>` and a phase nested in its umbrella (`pentest/recon`)."""
    for entry in sorted(os.listdir(SKILLS)):
        folder = os.path.join(SKILLS, entry)
        if not os.path.isdir(folder) or entry in ("scripts", "references", "assets"):
            continue
        if os.path.isfile(os.path.join(folder, "skill.rs")):
            yield entry, folder
            for child in sorted(os.listdir(folder)):
                candidate = os.path.join(folder, child)
                if os.path.isfile(os.path.join(candidate, "skill.rs")):
                    yield os.path.join(entry, child), candidate
            continue
        for child in sorted(os.listdir(folder)):
            candidate = os.path.join(folder, child)
            if os.path.isfile(os.path.join(candidate, "skill.rs")):
                yield os.path.join(entry, child), candidate
                for phase in sorted(os.listdir(candidate)):
                    nested = os.path.join(candidate, phase)
                    if os.path.isfile(os.path.join(nested, "skill.rs")):
                        yield os.path.join(entry, child, phase), nested


def main():
    curated = []
    merged = []
    imported = 0
    categories = {}
    for rel, path in walk_skills():
        source = os.path.join(path, "skill.rs")
        with open(source, encoding="utf-8", errors="replace") as handle:
            text = handle.read()
        folder = os.path.basename(rel)
        category = rel.split(os.sep)[0]
        categories[category] = categories.get(category, 0) + 1
        if "@generated" in text[:400]:
            if "merge-skills.py" in text[:400]:
                merged.append(f"{category}/{folder}")
            else:
                imported += 1
            continue
        name = field(text, "name") or folder
        summary = field(text, "summary")
        curated.append((f"{category}/{name}", summary[:150]))

    lines = [
        "---",
        "name: skills",
        "description: The table of contents for the skill tree: every skill is one skill.rs, with its instructions in GUIDE and its operations in Rust. Hand-written skills are listed here; the imported collection is resolved by name.",
        "index: true",
        "---",
        "",
        "# Skills",
        "",
        "One file per skill, grouped by category:",
        "",
        "```",
        "skills/<category>/<name>/skill.rs   `pub fn skill() -> Skill` (the ops) + `pub const GUIDE` (the instructions)",
        "```",
        "",
        "The folder is a location, never part of the name: a skill is named by the `name:` field in its",
        "file. A nested phase stays inside its umbrella (`security/pentest/recon` is `pentest-recon`).",
        "`CATEGORIES.md` lists the categories; `.categories.json` maps every skill to one.",
        "",
        "`skill list` prints every skill, `skill ops <name>` its operations, `skill run <name> <op>` runs",
        "one, and `skill run <name> guide` prints its instructions. The server exposes the same registry",
        "as the `skill_run` tool; the agent's brain (`roma`) indexes all of them and answers with",
        "`roma ask \"<task>\"`.",
        "",
        "## Hand-written skills",
        "",
        "| skill | what it does |",
        "| --- | --- |",
    ]
    for name, summary in curated:
        lines.append(f"| `{name}` | {summary.replace('|', '\\|')} |")
    lines += [
        "",
        "## Categories",
        "",
        "| category | skills |",
        "| --- | ---: |",
    ]
    for category in sorted(categories, key=lambda name: (-categories[name], name)):
        lines.append(f"| `{category}` | {categories[category]} |")
    lines += [
        "",
        "## Merged families",
        "",
        f"{len(merged)} skills, each folding a family of same or similar skills into one file: `list` the",
        "members, `show <member>` for one procedure, `read <member>/scripts/…` for its helpers. The",
        "members' instructions are verbatim in `GUIDE`, one `## <member>` section each. "
        + ", ".join(f"`{name}`" for name in merged[:18])
        + (" …" if len(merged) > 18 else ""),
        "",
        "## Imported collection",
        "",
        f"{imported} skills imported from the Agent Skills Collection, deduplicated by name (the largest",
        "source wins), with no family to merge into. Each is a single `skill.rs` with `GUIDE` (the",
        "original procedure) and the ops `guide`, `files`, `read` and `script`; bundled scripts and",
        "references stay beside it. They are not listed here one by one: use `skill list`, or",
        "`skill ops <name>` once you know the name.",
        "",
    ]
    with open(os.path.join(SKILLS, "SKILL.md"), "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines))
    print(f"curated {len(curated)}, merged {len(merged)}, single imported {imported}")


if __name__ == "__main__":
    main()
