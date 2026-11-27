#!/usr/bin/env python3
"""Independently compare the versioned schema with the official HTML tables.

Usage: python3 tools/verify_bot_api.py [--html /path/to/api.html]
Without --html this reads https://core.telegram.org/bots/api over HTTPS.
The response-type annotations are reviewed separately from the prose descriptions.
"""

import argparse
import hashlib
import json
import re
from dataclasses import dataclass, field
from html.parser import HTMLParser
from pathlib import Path
from urllib.request import urlopen


ROOT = Path(__file__).resolve().parents[1]


@dataclass
class Node:
    tag: str
    attributes: dict = field(default_factory=dict)
    children: list = field(default_factory=list)

    def text(self):
        return re.sub(r"\s+", " ", "".join(
            child.text() if isinstance(child, Node) else child for child in self.children
        )).strip()

    def find(self, tag):
        matches = []
        for child in self.children:
            if isinstance(child, Node):
                if child.tag == tag:
                    matches.append(child)
                matches.extend(child.find(tag))
        return matches


class Parser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.root = Node("root")
        self.stack = [self.root]

    def handle_starttag(self, tag, attributes):
        node = Node(tag, dict(attributes))
        self.stack[-1].children.append(node)
        if tag not in {"br", "hr", "img", "input", "meta", "link", "wbr"}:
            self.stack.append(node)

    def handle_endtag(self, tag):
        for index in range(len(self.stack) - 1, 0, -1):
            if self.stack[index].tag == tag:
                self.stack = self.stack[:index]
                break

    def handle_data(self, data):
        self.stack[-1].children.append(data)


def extract(html):
    parser = Parser()
    parser.feed(html)
    sections = []

    def walk(node):
        for child in node.children:
            if not isinstance(child, Node):
                continue
            if child.tag == "h4":
                sections.append({"name": child.text(), "nodes": []})
            elif sections and child.tag in {"p", "table", "ul", "ol", "blockquote"}:
                sections[-1]["nodes"].append(child)
            else:
                walk(child)

    walk(parser.root)
    result = {"types": {}, "methods": {}}
    for section in sections:
        name = section["name"]
        if not re.fullmatch(r"[A-Za-z][A-Za-z0-9]*", name):
            continue
        nodes = section["nodes"]
        tables = [node for node in nodes if node.tag == "table"]
        fields = []
        for table in tables[:1]:
            rows = table.find("tr")
            if not rows or not rows[0].text().startswith(("Field", "Parameter")):
                continue
            for row in rows[1:]:
                cells = [cell.text() for cell in row.find("td")]
                if len(cells) not in {3, 4}:
                    raise ValueError(f"Unsupported official table shape for {name}")
                fields.append({
                    "name": cells[0],
                    "type": cells[1],
                    "required": cells[2] == "Yes" if len(cells) == 4 else not cells[2].startswith("Optional"),
                    "description": cells[-1],
                })
        definition = {"fields": fields}
        if name[0].isupper() and not fields:
            definition["variants"] = [
                anchor.text() for node in nodes if node.tag == "ul"
                for anchor in node.find("a") if anchor.attributes.get("href", "").startswith("#")
            ]
        result["types" if name[0].isupper() else "methods"][name] = definition
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--html", type=Path)
    arguments = parser.parse_args()
    if arguments.html:
        raw = arguments.html.read_bytes()
    else:
        with urlopen("https://core.telegram.org/bots/api", timeout=30) as response:
            raw = response.read(4 * 1024 * 1024)
    html = raw.decode("utf-8")
    if "Bot API 10.5" not in html:
        raise SystemExit("The official page is no longer the reviewed Bot API 10.5 source")
    official = extract(html)
    schema = json.loads((ROOT / "protocol/bot-api-10.5.json").read_text())
    failures = []
    for group in ("types", "methods"):
        if official[group].keys() != schema[group].keys():
            failures.append(f"{group} inventory differs: {set(official[group]) ^ set(schema[group])}")
        for name, definition in official[group].items():
            if name not in schema[group]:
                continue
            for key, value in definition.items():
                if value != schema[group][name].get(key):
                    failures.append(f"{group}.{name}.{key} differs from the official source")
    if failures:
        raise SystemExit("\n".join(failures))
    print(f'Official HTML SHA-256: {hashlib.sha256(raw).hexdigest()}')
    print(f'Verified {len(official["methods"])} methods, {len(official["types"])} types and all field tables and union lists')


if __name__ == "__main__":
    main()
