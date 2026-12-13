#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Package an installable ClearWave app (.cwa) from its ELF.

A package is the 64-byte CWA1 header, the assets, then the code, exactly as
the Lab streams it to the radio. The layout matches firmware/core/src/app.rs.
"""
import argparse
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / ".reference/arm-gnu-toolchain-13.3.rel1-x86_64-arm-none-eabi/bin"
CODE_BASE = 0x2000_0000
CODE_MAX = 0x1000 - 4  # the last word holds the SDK's API pointer
ASSET_MAX = 0x1000 - 0x40 - 32
API_LEVEL = 5  # the newest level this tool knows; packages declare their own
API_BIG = 4  # big apps (app mode) need level 4
FLAG_BIG = 1
BIG_STORED_MAX = 0x2000 - 64 - 32  # a slot less the header and settings store
BIG_RAM_MAX = 0x2400


def tool(name):
    local = TOOLS / name
    return local if local.exists() else shutil.which(name) or name


def crc(data):
    return zlib.crc32(data) & 0xFFFF_FFFF


def header(name, version, code, assets, entry, api=2, ram_len=0):
    raw = bytearray(64)
    raw[:4] = b"CWA1"
    struct.pack_into("<HHIIHHIII", raw, 4, 1, api, len(code), crc(code), len(assets), FLAG_BIG if ram_len else 0,
                     crc(assets), entry, CODE_BASE)
    raw[32:48] = name.encode("ascii").ljust(16, b"\0")
    raw[48:56] = version.encode("ascii").ljust(8, b"\0")
    struct.pack_into("<I", raw, 56, ram_len)
    struct.pack_into("<I", raw, 60, crc(bytes(raw[:60])))
    return bytes(raw)


def package(elf, name, version, assets=b"", api=2):
    if api not in range(1, API_LEVEL + 1):
        sys.exit(f"API level {api} is unknown; this tool knows 1 to {API_LEVEL}.")
    if not (0 < len(name) <= 16 and all(32 <= ord(c) < 127 for c in name)):
        sys.exit("The name must be 1-16 printable ASCII characters.")
    if not (0 < len(version) <= 8 and version.isascii()):
        sys.exit("The version must be 1-8 ASCII characters.")
    code = subprocess.run([tool("arm-none-eabi-objcopy"), "-O", "binary", "-j", ".text", elf, "/dev/stdout"],
                          check=True, capture_output=True).stdout
    symbols = subprocess.run([tool("arm-none-eabi-nm"), elf], check=True, capture_output=True, text=True).stdout
    entry = next((int(line.split()[0], 16) for line in symbols.splitlines()
                  if line.endswith(" cw_app_main")), None)
    if entry is None or not CODE_BASE <= entry < CODE_BASE + len(code):
        sys.exit("No cw_app_main inside the code: use clearwave_app::entry! and app.x.")
    if len(assets) > ASSET_MAX:
        sys.exit(f"Assets are {len(assets)} bytes; apps hold at most {ASSET_MAX}.")
    # A big app (app-big.x) marks the end of its RAM image.
    ram_end = next((int(line.split()[0], 16) for line in symbols.splitlines()
                    if line.endswith(" __cw_ram_end")), None)
    ram_len = 0
    if ram_end is not None:
        ram_len = ram_end - CODE_BASE
        api = max(api, API_BIG)
        if not 0 < len(code) <= ram_len <= BIG_RAM_MAX:
            sys.exit(f"The RAM image is {ram_len} bytes; big apps hold at most {BIG_RAM_MAX}.")
        if len(code) + len(assets) + 3 > BIG_STORED_MAX:
            sys.exit(f"Code and assets are {len(code) + len(assets)} bytes; a big app stores at most {BIG_STORED_MAX - 3}.")
    elif not 0 < len(code) <= CODE_MAX:
        sys.exit(f"Code is {len(code)} bytes; apps hold at most {CODE_MAX}. Set big = true for app mode.")
    return header(name, version, code, assets, (entry - CODE_BASE) & ~1, api, ram_len) + assets + code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("elf", type=Path)
    parser.add_argument("--name", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--assets", type=Path)
    parser.add_argument("--api", type=int, default=2, help="lowest API level the app needs")
    parser.add_argument("-o", "--output", type=Path, required=True)
    args = parser.parse_args()
    assets = args.assets.read_bytes() if args.assets else b""
    data = package(args.elf, args.name, args.version, assets, args.api)
    args.output.write_bytes(data)
    print(f"{args.output.name}: {args.name} {args.version}, {len(data)} bytes")


if __name__ == "__main__":
    main()
