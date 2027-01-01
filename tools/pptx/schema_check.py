#!/usr/bin/env python3
"""Schema check of a pptx: uvx --with lxml python schema_check.py XSD_DIR FILE.pptx

Validates the PresentationML parts (presentation, slides, layouts, masters, notes) against
the ECMA-376 Transitional schemas in XSD_DIR (pml.xsd; tools/pptx/setup.sh fetches them).
PowerPoint is strict about element order and unknown elements ("needs repair"); ONLYOFFICE
is not, so this is the stand-in. Markup-compatibility content (mc:AlternateContent, then
its Fallback; attributes and elements of namespaces the schemas do not know, outside
extension lists) is resolved first, as a consumer would. Exit 1 with the first errors per
part.
"""

import pathlib
import sys
import zipfile

from lxml import etree

MC = "http://schemas.openxmlformats.org/markup-compatibility/2006"
KNOWN = {
    "http://schemas.openxmlformats.org/presentationml/2006/main",
    "http://schemas.openxmlformats.org/drawingml/2006/main",
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    "http://schemas.openxmlformats.org/drawingml/2006/table",
    "http://schemas.openxmlformats.org/drawingml/2006/chart",
    "http://schemas.openxmlformats.org/drawingml/2006/diagram",
    "http://schemas.openxmlformats.org/drawingml/2006/picture",
    "http://www.w3.org/XML/1998/namespace",
}
PARTS = ("ppt/slides/", "ppt/slideLayouts/", "ppt/slideMasters/", "ppt/notesSlides/", "ppt/notesMasters/")


def namespace(name):
    return name[1:].split("}")[0] if name.startswith("{") else None


def resolve_mc(root):
    for alternate in list(root.iter(f"{{{MC}}}AlternateContent")):
        fallback = alternate.find(f"{{{MC}}}Fallback")
        parent = alternate.getparent()
        at = parent.index(alternate)
        parent.remove(alternate)
        if fallback is not None:
            for k, child in enumerate(list(fallback)):
                parent.insert(at + k, child)
    for element in root.iter():
        for attribute in list(element.attrib):
            ns = namespace(attribute)
            if ns and ns not in KNOWN:
                del element.attrib[attribute]
    for element in list(root.iter()):
        if not isinstance(element.tag, str):
            continue
        ns = namespace(element.tag)
        parent = element.getparent()
        in_extension = parent is not None and isinstance(parent.tag, str) and parent.tag.endswith("}ext")
        if ns and ns not in KNOWN and parent is not None and not in_extension:
            parent.remove(element)
    etree.cleanup_namespaces(root)
    return root


def checked(name):
    return name == "ppt/presentation.xml" or (name.startswith(PARTS) and name.endswith(".xml"))


def main(xsd_dir, path):
    schema = etree.XMLSchema(etree.parse(str(pathlib.Path(xsd_dir) / "pml.xsd")))
    try:
        package = zipfile.ZipFile(path)
    except (zipfile.BadZipFile, OSError) as e:
        print(f"schema_check: not a zip package: {e}")
        return 1
    bad = 0
    for name in sorted(filter(checked, package.namelist())):
        try:
            root = resolve_mc(etree.fromstring(package.read(name)))
        except etree.XMLSyntaxError as e:
            print(f"schema_check: {name}: not well-formed: {e}")
            bad += 1
            continue
        if not schema.validate(etree.ElementTree(root)):
            bad += 1
            errors = list(schema.error_log)
            for e in errors[:3]:
                print(f"schema_check: {name}:{e.line}: {e.message[:300]}")
            if len(errors) > 3:
                print(f"schema_check: {name}: ... {len(errors) - 3} more")
    return bad


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1], sys.argv[2]) else 0)
