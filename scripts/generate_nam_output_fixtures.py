"""Deterministic tiny NAM output fixtures; no network or upstream source changes.

Usage: generate_nam_output_fixtures.py [ROOT], written under ROOT/fixtures/levels/nam-output, ROOT
being this repository's root by default.
"""
import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]
folder = root / "fixtures/levels/nam-output"
folder.mkdir(parents=True, exist_ok=True)
manifest = {}
# The loudness of the engine's reference recording: a model that only multiplies by `gain` measures
# it plus the gain in decibels, and Normalized corrects it by -18 minus that.
REFERENCE = -36.46136881213364


def corrected_by(decibels):
    """The gain of a model Normalized corrects by `decibels`, to nine digits: the last ones of a
    power differ between systems, and the fixtures' bytes must not."""
    return float(f"{10 ** ((-18 - decibels - REFERENCE) / 20):.9g}")


# Each model multiplies by a gain. "double" declares the loudness of "half", of another gain, and
# "absent", "null" and "metadata-null" declare none: Normalized goes by what the model does.
calibrated = {"loudness": -30, "input_level_dbu": 12.3, "output_level_dbu": -2.5}
models = {"half": (calibrated, 0.5), "double": (calibrated, 2.0),
          "upper": ({}, corrected_by(59.99)), "lower": ({}, corrected_by(-59.99)),
          "too-quiet": ({}, corrected_by(60.01)), "too-loud": ({}, corrected_by(-60.01)),
          "silent": ({"loudness": -18}, 0.0),
          "null": ({"loudness": None}, 0.5), "absent": ({}, 0.5), "metadata-null": (None, 0.5),
          "bad-string": ({"loudness": "unknown"}, 0.5), "bad-bool": ({"loudness": True}, 0.5),
          "bad-metadata": ([], 0.5), "bad-input": ({"loudness": -30, "input_level_dbu": "12"}, 0.5),
          "bad-output": ({"loudness": -30, "output_level_dbu": []}, 0.5)}
for name, (metadata, gain) in models.items():
    model = {"architecture": "Linear", "config": {"bias": False, "in_channels": 1, "out_channels": 1, "receptive_field": 1},
             "metadata": metadata, "sample_rate": 48000, "version": "0.5.4", "weights": [gain]}
    payload = (json.dumps(model, sort_keys=True, separators=(",", ":")) + "\n").encode()
    path = folder / (name + ".nam")
    path.write_bytes(payload)
    manifest[name] = {"path": path.relative_to(root).as_posix(), "sha256": hashlib.sha256(payload).hexdigest()}
(folder / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8", newline="\n")
