#!/usr/bin/env python3
"""Regenerate desktop bundle and tray icons (ImageMagick)."""
from pathlib import Path
import struct
import subprocess
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
icons = root / "src-tauri/icons"
resources = root / "src-tauri/resources"

def magick(*args):
    subprocess.run(["magick", *map(str, args)], check=True)

def png(image, size, target):
    magick(image, "-resize", f"{size}x{size}!", "-strip", "-depth", "8", f"PNG32:{target}")

with TemporaryDirectory(prefix="monteblanc-icons-") as work:
    tmp = Path(work)
    source = tmp / "master.png"
    magick("-background", "none", assets / "monteblanc.svg", "-strip", f"PNG32:{source}")
    desktop = {
        "32x32.png": 32, "64x64.png": 64, "128x128.png": 128,
        "128x128@2x.png": 256, "icon.png": 512, "logo.png": 1024,
        "StoreLogo.png": 50,
    }
    for size in (30, 44, 71, 89, 107, 142, 150, 284, 310):
        desktop[f"Square{size}x{size}Logo.png"] = size
    for name, size in desktop.items():
        png(source, size, icons / name)
    # Apple's ICNS container supports PNG-backed icon elements; duplicating the
    # small sizes under their Retina tags preserves their intended scale.
    icns_sizes = {
        "icp4": 16, "icp5": 32, "icp6": 64, "ic07": 128, "ic08": 256,
        "ic09": 512, "ic10": 1024, "ic11": 32, "ic12": 64,
        "ic13": 256, "ic14": 512,
    }
    chunks = b""
    for tag, size in icns_sizes.items():
        icon = tmp / f"icns-{size}.png"
        if not icon.exists():
            png(source, size, icon)
        data = icon.read_bytes()
        chunks += tag.encode("ascii") + struct.pack(">I", 8 + len(data)) + data
    (icons / "icon.icns").write_bytes(b"icns" + struct.pack(">I", 8 + len(chunks)) + chunks)
    magick(source, "-define", "icon:auto-resize=256,64,48,32,24,16", icons / "icon.ico")
    template = (assets / "monteblanc-tray.svg").read_text()
    states = {
        "idle": "",
        "idle_warning": '<path d="M19 56h26" stroke="currentColor" stroke-width="4" stroke-linecap="round"/>',
        "recording": '<circle cx="32" cy="54" r="5" fill="currentColor"/>',
        "transcribing": '<circle cx="20" cy="54" r="2.6" fill="currentColor"/><circle cx="32" cy="54" r="2.6" fill="currentColor"/><circle cx="44" cy="54" r="2.6" fill="currentColor"/>',
    }
    colored = {"idle": "handy", "idle_warning": "handy_warning",
               "recording": "recording", "transcribing": "transcribing"}
    tray = tmp / "tray.svg"
    for state, badge in states.items():
        for color, name in [
            ("#F7FBFF", "tray_" + state), ("#172A49", "tray_" + state + "_dark"),
            ("#509ACA", colored[state]),
        ]:
            tray.write_text(template.replace("</svg>", badge + "</svg>").replace("currentColor", color))
            magick("-background", "none", tray, "-strip", "-depth", "8", f"PNG32:{resources / (name + '.png')}")
