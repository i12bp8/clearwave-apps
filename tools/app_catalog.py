#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Package every app in radio-apps/ and write the Lab's catalog.json."""
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from pack_app import package  # noqa: E402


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
        data = package(elf, title, meta["version"], assets.read_bytes() if assets.exists() else b"")
        file = f"{meta['name']}.cwa"
        (out / file).write_bytes(data)
        if meta["metadata"]["clearwave"].get("runtime"):
            (out / "runtime.json").write_text(json.dumps({"sha256": hashlib.sha256(data).hexdigest()}) + "\n")
            continue
        catalog.append({
            "id": meta["name"],
            "name": title,
            "version": meta["version"],
            "description": meta.get("description", ""),
            "file": file,
            "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
        })
        print(f"{file}: {title} {meta['version']}, {len(data)} bytes")
    (out / "catalog.json").write_text(json.dumps({"apps": catalog}, indent=2) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
