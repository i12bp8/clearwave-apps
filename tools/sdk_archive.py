#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Build a reproducible SDK archive from an explicit source allowlist."""
from pathlib import Path
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
FILES = ["rust-toolchain.toml", "LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md",
         "firmware/core/src/app.rs", "firmware/core/src/runtime.rs", "radio-apps/.cargo/config.toml",
         "radio-apps/Cargo.lock", "radio-apps/Cargo.toml", "radio-apps/README.md",
         "tools/build_apps.sh", "tools/pack_app.py", "tools/app_catalog.py",
         "radio-apps/instruments.rs", "radio-apps/widget.rs",
         "radio-apps/*/Cargo.toml", "radio-apps/*/build*.rs", "radio-apps/*/src/**/*.rs",
         "radio-apps/sdk/RUNTIME.md", "radio-apps/sdk/app-big.x", "radio-apps/*/app.x", "radio-apps/*/preview.pbm", "radio-apps/*/assets.bin"]


def archive(out):
    with zipfile.ZipFile(out, "w") as package:
        # Package only the SDK and tools. Keep unpublished examples private.
        for name, data in {
            "radio-apps/Cargo.toml": '[workspace]\nmembers = ["sdk"]\nresolver = "3"\n\n[profile.release]\n'
                'opt-level = "z"\nlto = true\ncodegen-units = 1\npanic = "abort"\n',
            "README.md": "Create a package beside radio-apps/sdk and add it to the workspace members. "
                "Use the entry example in sdk/src/lib.rs and sdk/build-app.rs. "
                "Run cargo generate-lockfile --offline inside radio-apps, then tools/build_apps.sh from the root. "
                "Private builds go to target/app-candidates.\n",
        }.items():
            package.writestr(zipfile.ZipInfo("clearwave-sdk/" + name), data)
        for pattern in ["rust-toolchain.toml", "LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md",
                        "firmware/core/src/app.rs", "firmware/core/src/runtime.rs", "radio-apps/.cargo/config.toml",
                        "radio-apps/sdk/Cargo.toml", "radio-apps/sdk/RUNTIME.md", "radio-apps/sdk/src/*.rs",
                        "radio-apps/sdk/app.x", "radio-apps/sdk/app-big.x", "radio-apps/sdk/build-app.rs",
                        "tools/pack_app.py", "tools/app_catalog.py", "tools/clearapp.py", "tools/build_apps.sh"]:
            for file in sorted(ROOT.glob(pattern)):
                if file.resolve() != file or "target" in file.relative_to(ROOT).parts:
                    raise ValueError(f"Unexpected SDK input {file}")
                name = str(file.relative_to(ROOT))
                member = zipfile.ZipInfo("clearwave-sdk/" + name)
                member.external_attr = (0o100755 if name.endswith(".sh") else 0o100644) << 16
                package.writestr(member, file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)


if __name__ == "__main__":
    archive(sys.argv[1])
