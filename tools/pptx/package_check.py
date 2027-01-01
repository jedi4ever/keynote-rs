#!/usr/bin/env python3
"""Package check of a pptx, the strictness ONLYOFFICE lacks: package_check.py FILE.pptx

ONLYOFFICE renders a pptx whose slide XML is cut in half (slide drawn blank) or whose slide
part is missing without any error. This catches those: every XML part well-formed, every
internal relationship target present, every part covered by [Content_Types].xml, every
slide listed in presentation.xml reachable. Exit 1 with one line per problem.
"""

import posixpath
import sys
import xml.etree.ElementTree as ET
import zipfile

R = "{http://schemas.openxmlformats.org/package/2006/relationships}"
CT = "{http://schemas.openxmlformats.org/package/2006/content-types}"
P = "{http://schemas.openxmlformats.org/presentationml/2006/main}"
RID = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"


def parse_parts(package, names):
    trees, problems = {}, []
    for name in sorted(names):
        if name.endswith((".xml", ".rels")):
            try:
                trees[name] = ET.fromstring(package.read(name))
            except ET.ParseError as e:
                problems.append(f"{name}: not well-formed XML ({e})")
    return trees, problems


def content_types(trees, names):
    types = trees.get("[Content_Types].xml")
    if types is None:
        return ["[Content_Types].xml missing or broken"]
    problems = []
    defaults = {d.get("Extension", "").lower() for d in types.iter(CT + "Default")}
    overrides = {o.get("PartName", "").lstrip("/") for o in types.iter(CT + "Override")}
    for name in names:
        if name.endswith("/") or name == "[Content_Types].xml":
            continue
        if name not in overrides and name.rsplit(".", 1)[-1].lower() not in defaults:
            problems.append(f"{name}: no content type")
    problems += [f"content type override for missing part /{o}" for o in overrides if o not in names]
    return problems


def relationships(trees, names):
    """Problems, and the relationship tree of each source part."""
    problems, rels_of = [], {}
    for name, tree in trees.items():
        if not name.endswith(".rels"):
            continue
        base = posixpath.dirname(posixpath.dirname(name))
        source = posixpath.basename(name)[: -len(".rels")]
        rels_of[f"{base}/{source}" if base else source] = tree
        for rel in tree.iter(R + "Relationship"):
            if rel.get("TargetMode") == "External":
                continue
            target = rel.get("Target", "")
            full = target.lstrip("/") if target.startswith("/") else posixpath.normpath(posixpath.join(base, target))
            if full not in names:
                problems.append(f"{name}: {rel.get('Id')} -> missing part {full}")
    return problems, rels_of


def check(path):
    try:
        package = zipfile.ZipFile(path)
    except (zipfile.BadZipFile, OSError) as e:
        return [f"not a zip package: {e}"]
    names = set(package.namelist())
    trees, problems = parse_parts(package, names)
    problems += content_types(trees, names)
    found, rels_of = relationships(trees, names)
    problems += found
    presentation = trees.get("ppt/presentation.xml")
    listed = rels_of.get("ppt/presentation.xml")
    if presentation is None:
        problems.append("ppt/presentation.xml missing or broken")
    elif listed is not None:
        ids = {r.get("Id") for r in listed.iter(R + "Relationship")}
        for slide in presentation.iter(P + "sldId"):
            if slide.get(RID) not in ids:
                problems.append(f"presentation.xml: slide {slide.get('id')} has no relationship {slide.get(RID)}")
    return problems


if __name__ == "__main__":
    found = check(sys.argv[1])
    for problem in found:
        print("package_check:", problem)
    sys.exit(1 if found else 0)
