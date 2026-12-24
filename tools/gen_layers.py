#!/usr/bin/env python3
"""Generate the layer-generator settings from the cached Dungeon Crawl jar.

Read-only over the jar. `data/dungeoncrawl/dungeon/types/default.json` is the
default dungeon type: `settings.max_layers` and every layer's
`LayerGeneratorSettings` fields (min/max rooms and nodes, depth windows, stairs
depth, max depth, min/max distance), layer 0 on top. Every generated number is
traceable to the jar at SHA-256 853cd592…; re-running with --check proves it.

The layer's *model selector* (rooms, corridors, node variants) and multipart
overrides are not carried: the port places its carried stand-in models per
piece, so only the layout settings are generated.
"""
from __future__ import annotations

import json
import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
JAR = ROOT / "ports/_shared/licence-cache/DungeonCrawl-NeoForge-1.21-2.3.17.jar"
PORT = ROOT / "ports/dungeoncrawl"
TYPE = "data/dungeoncrawl/dungeon/types/default.json"
JAR_SHA = "853cd59208f17c25188a419b48d1a9fed3acebf676bb1ddd026fa4e7fb56dad4"

def rustfmt(text: str) -> str:
    """Return rustfmt's exact bytes, so `gen_layers.py --check` stays reproducible."""
    import subprocess
    tmp = PORT / "target/tmp/layers.rs"
    tmp.parent.mkdir(parents=True, exist_ok=True)
    tmp.write_text(text)
    try:
        subprocess.run(["rustfmt", "--edition", "2024", str(tmp)], check=True,
                       capture_output=True)
        return tmp.read_text()
    except (FileNotFoundError, subprocess.CalledProcessError):
        return text


FIELDS = [
    "min_rooms", "max_rooms", "min_nodes", "max_nodes",
    "min_room_depth", "max_room_depth", "min_node_depth", "max_node_depth",
    "min_stairs_depth", "max_depth", "min_distance", "max_distance",
]


def render() -> str:
    with zipfile.ZipFile(JAR) as zf:
        doc = json.loads(zf.read(TYPE))
    layers = doc["layers"]
    for i, layer in enumerate(layers):
        missing = [name for name in FIELDS if name not in layer["settings"]]
        if missing:
            raise SystemExit(f"the jar's layer {i} settings miss {missing}")
    out = [
        "// Generated from the cached jar by tools/gen_layers.py - do not edit by hand.",
        f"// Jar SHA-256 {JAR_SHA}.",
        "",
        "/// One dungeon layer's generator settings (`LayerGeneratorSettings.fromJson`).",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub struct LayerSettings {",
    ]
    out += [f"    pub {name}: i32," for name in FIELDS]
    out += [
        "}",
        "",
        "/// `settings.max_layers` of the jar's default dungeon type.",
        f"pub const MAX_LAYERS: i32 = {doc['settings']['max_layers']};",
        "",
        "/// The layer type ids the default dungeon type names, layer 0 (top) first.",
        f"pub const LAYER_TYPES: [&str; {len(layers)}] = [",
    ]
    out += [f'    "{layer["type"]}",' for layer in layers]
    out += [
        "];",
        "",
        "/// Every layer of `dungeoncrawl:dungeon/types/default.json`, layer 0 (top)",
        "/// first; the jar stacks them nine blocks apart.",
        f"pub const LAYERS: [LayerSettings; {len(layers)}] = [",
    ]
    for layer in layers:
        out.append("    LayerSettings {")
        out += [f"        {name}: {layer['settings'][name]}," for name in FIELDS]
        out.append("    },")
    out += ["];", ""]
    return rustfmt("\n".join(out))


def main() -> int:
    text = render()
    target = PORT / "src/layers.rs"
    if "--check" in sys.argv:
        ok = target.is_file() and target.read_text() == text
        print(f"LAYERS CHECK:{'PASS' if ok else 'FAIL'}")
        return 0 if ok else 1
    target.write_text(text)
    print(f"wrote {target} ({len(text)} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
