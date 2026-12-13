#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Package every app in radio-apps/ and write a private candidate catalog."""
import base64
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from pack_app import package  # noqa: E402


def validate_buttons(rows):
    if not isinstance(rows, list) or len(rows) > 24:
        raise ValueError("Expected up to 24 button guide rows")
    for row in rows:
        if not isinstance(row, dict) or set(row) - {"keys", "sequence", "action"}:
            raise ValueError("Unexpected button guide field")
        keys, action = row.get("keys"), row.get("action")
        if not isinstance(keys, list) or not 1 <= len(keys) <= 5 or not all(
            isinstance(k, str) and k.strip() == k and 1 <= len(k) <= 10 for k in keys
        ):
            raise ValueError("Provide 1 to 5 short key labels")
        if not isinstance(action, str) or not action.strip() or len(action) > 140:
            raise ValueError("Provide a button action up to 140 characters")
        if not isinstance(row.get("sequence", False), bool):
            raise ValueError("sequence must be boolean")


def main(apps, out):
    catalog = []
    titles = set()
    for manifest in sorted(apps.glob("*/Cargo.toml")):
        meta = tomllib.loads(manifest.read_text())["package"]
        title = meta.get("metadata", {}).get("clearwave", {}).get("title")
        if not title:
            continue  # the SDK and helpers
        if not re.fullmatch(r"[a-z0-9-]+", meta["name"]) or manifest.parent.name != meta["name"]:
            sys.exit(f"{manifest}: use a lowercase package name matching the directory")
        if title.casefold() in titles or title != title.strip():
            sys.exit(f"{manifest}: duplicate or padded app title")
        titles.add(title.casefold())
        if bool(meta["metadata"]["clearwave"].get("runtime")) != (meta["name"] == "script"):
            sys.exit(f"{manifest}: only the script engine may be the runtime")
        elf = apps / "target/thumbv6m-none-eabi/release" / meta["name"]
        assets = manifest.parent / "assets.bin"
        data = package(elf, title, meta["version"], assets.read_bytes() if assets.exists() else b"",
                       meta["metadata"]["clearwave"].get("api", 2))
        file = f"{meta['name']}.cwa"
        (out / file).write_bytes(data)
        if meta["metadata"]["clearwave"].get("runtime"):
            (out / "runtime.json").write_text(json.dumps({"sha256": hashlib.sha256(data).hexdigest()}) + "\n")
            continue
        github = meta["metadata"]["clearwave"].get("github")
        if not isinstance(github, str) or not re.fullmatch(r"[a-zA-Z0-9](?:-?[a-zA-Z0-9])*", github) or len(github) > 39:
            sys.exit(f"{manifest}: set package.metadata.clearwave.github to the author's GitHub username without @")
        info = meta["metadata"]["clearwave"]
        category = info.get("category", "Other")
        controls = info.get("controls", "")
        if category not in ("Audio", "Decode", "Explore", "Measure", "Other"):
            sys.exit(f"{manifest}: choose Audio, Decode, Explore, Measure or Other")
        if not isinstance(controls, str) or len(controls) > 160:
            sys.exit(f"{manifest}: controls must be a short string (up to 160 characters)")
        catalog.append({
            "id": meta["name"],
            "name": title,
            "github": github,
            "category": category,
            "controls": controls,
            "version": meta["version"],
            "description": meta.get("description", ""),
            "file": file,
            "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
        })
        buttons = info.get("buttons", [])
        validate_buttons(buttons)
        if buttons:
            catalog[-1]["buttons"] = buttons
        preview = manifest.parent / "preview.pbm"
        if preview.exists():
            bitmap = preview.read_bytes()
            if len(bitmap) != 1034 or not bitmap.startswith(b"P4\n128 64\n"):
                sys.exit(f"{preview}: expected a binary 128 x 64 PBM capture")
            catalog[-1]["screen"] = base64.b64encode(bitmap[10:]).decode("ascii")
        print(f"{file}: {title} {meta['version']}, {len(data)} bytes")
    (out / "catalog.json").write_text(json.dumps({"apps": catalog}, indent=2) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
