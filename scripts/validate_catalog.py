#!/usr/bin/env python3
"""CI validator for catalog/models.json — schema, hashes, and expected shape."""
import json
import re
import sys
from pathlib import Path

SHA_RE = re.compile(r"^[0-9a-f]{64}$")


def main() -> int:
    path = Path(__file__).resolve().parent.parent / "catalog" / "models.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    errors: list[str] = []

    if data.get("schema_version") != 1:
        errors.append("schema_version must be 1")
    packs = data.get("packs") or []
    if len(packs) < 43:
        errors.append(f"expected >= 43 packs, found {len(packs)}")

    official = [p for p in packs if p["kind"] == "language-pack" and not p.get("optional")]
    if len(official) != 38:
        errors.append(f"expected 38 official language packs, found {len(official)}")

    companions = {p["id"] for p in packs if p["kind"] != "language-pack" and not p.get("optional")}
    for want in ("silero_vad", "tinylid", "tinypar"):
        if want not in companions:
            errors.append(f"missing companion {want}")

    optional = [p for p in packs if p.get("optional")]
    if not any(p["license"] == "GPL-3.0" for p in optional):
        errors.append("optional GPL-3.0 community packs missing")
    if any(not p.get("optional") for p in packs if p["license"] == "GPL-3.0"):
        errors.append("GPL-3.0 packs must be optional")

    seen = set()
    for p in packs:
        pid = p.get("id", "")
        if pid in seen:
            errors.append(f"duplicate id {pid}")
        seen.add(pid)
        if not SHA_RE.match(p.get("sha256", "")):
            errors.append(f"bad sha256 for {pid}")
        if not p.get("size_bytes"):
            errors.append(f"bad size for {pid}")
        if not str(p.get("url", "")).startswith("https://"):
            errors.append(f"bad url for {pid}")
        if p["kind"] == "language-pack" and not p.get("languages"):
            errors.append(f"language-pack {pid} has no languages")

    fa = next((p for p in packs if p["id"] == "fa"), None)
    if not fa or fa.get("architecture") != "zapformer":
        errors.append("fa pack must exist with zapformer architecture")

    if errors:
        for e in errors:
            print(f"ERROR: {e}")
        return 1
    print(f"OK: catalog valid — {len(official)} official packs, {len(companions)} companions, {len(optional)} optional community packs")
    return 0


if __name__ == "__main__":
    sys.exit(main())
