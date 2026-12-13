# SPDX-License-Identifier: Apache-2.0
"""Build a Q13 Goertzel tuning table at 1 Hz intervals from 500 through 2,000 Hz."""
import math
from pathlib import Path
import struct
Path(__file__).with_name("assets.bin").write_bytes(b"".join(
    struct.pack("<h", round(16384 * math.cos(math.tau * hz / 8000))) for hz in range(500, 2001)))
