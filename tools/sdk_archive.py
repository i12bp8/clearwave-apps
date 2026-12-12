#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Build a reproducible SDK archive from an explicit source allowlist."""
from pathlib import Path
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
FILES = ["rust-toolchain.toml", "LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md",
         "firmware/core/src/app.rs", "radio-apps/.cargo/config.toml",
         "radio-apps/Cargo.lock", "radio-apps/Cargo.toml", "radio-apps/README.md",
         "tools/build_apps.sh", "tools/pack_app.py", "tools/app_catalog.py",
         "radio-apps/*/Cargo.toml", "radio-apps/*/build*.rs", "radio-apps/*/src/**/*.rs",
         "radio-apps/*/app.x", "radio-apps/*/assets.bin"]


def archive(out):
    with zipfile.ZipFile(out, "w") as package:
        for pattern in FILES:
            for file in sorted(ROOT.glob(pattern)):
                if file.resolve() != file or "target" in file.relative_to(ROOT).parts:
                    raise ValueError(f"Unexpected SDK input {file}")
                name = str(file.relative_to(ROOT))
                member = zipfile.ZipInfo("clearwave-sdk/" + name)
                member.external_attr = (0o100755 if name.endswith(".sh") else 0o100644) << 16
                package.writestr(member, file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)


if __name__ == "__main__":
    archive(sys.argv[1])
