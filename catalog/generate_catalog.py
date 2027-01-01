#!/usr/bin/env python3
"""Generate catalog/models.json — the AvaFlow model manifest.

Sources (queried live, cross-verified against each other):
  1. Hugging Face tree API for TelegramMessenger/TinyASR        → exact byte sizes + LFS sha256
  2. upstream checkpoints/manifest.json                          → architecture + runtime_sha256
  3. Hugging Face tree API for Reza2kn/Shenava-Rizeh-v1.{5,6}    → optional GPL-3.0 Persian packs

Validation is strict: the script fails (non-zero exit) if the pack count is
wrong, any sha256 is malformed, or the two hash sources disagree.

stdlib only — no pip dependencies.
"""

from __future__ import annotations

import json
import os
import re
import sys
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

HF_UPSTREAM = "TelegramMessenger/TinyASR"
SHENAVA_V16 = "Reza2kn/Shenava-Rizeh-v1.6"
SHENAVA_V15 = "Reza2kn/Shenava-Rizeh-v1.5"
ENGINE_REPO = "dkaraush/tinyasr"
ENGINE_MIN_COMMIT = "ded454f"
SCHEMA_VERSION = 1
MIN_LANG_PACKS = 38

LANG_DISPLAY = {
    "af": "Afrikaans", "am": "Amharic", "ar": "Arabic", "as": "Assamese", "az": "Azerbaijani",
    "be": "Belarusian", "bg": "Bulgarian", "bn": "Bengali",
    "bs": "Bosnian", "ckb": "Kurdish (Sorani)", "cs": "Czech", "da": "Danish",
    "de": "German", "el": "Greek", "en": "English", "es": "Spanish",
    "et": "Estonian", "fa": "Persian", "fi": "Finnish", "fr": "French",
    "gu": "Gujarati", "he": "Hebrew", "hi": "Hindi", "hr": "Croatian",
    "hu": "Hungarian", "id": "Indonesian", "is": "Icelandic", "it": "Italian",
    "hy": "Armenian", "ja": "Japanese", "ka": "Georgian", "kk": "Kazakh",
    "km": "Khmer", "kmr": "Kurdish (Kurmanji)",
    "ba": "Bashkir", "kn": "Kannada", "ko": "Korean", "ku": "Kurdish", "ky": "Kyrgyz",
    "lo": "Lao", "lt": "Lithuanian", "lv": "Latvian", "mk": "Macedonian",
    "ml": "Malayalam", "mn": "Mongolian", "mr": "Marathi", "ms": "Malay",
    "my": "Burmese", "nl": "Dutch", "no": "Norwegian", "or": "Odia",
    "pa": "Punjabi", "pl": "Polish", "pt": "Portuguese", "ro": "Romanian",
    "ru": "Russian", "si": "Sinhala", "sk": "Slovak", "sl": "Slovenian",
    "sq": "Albanian", "sr": "Serbian", "sv": "Swedish", "ta": "Tamil",
    "te": "Telugu", "tg": "Tajik", "th": "Thai", "tk": "Turkmen",
    "tr": "Turkish", "tt": "Tatar", "uk": "Ukrainian", "ur": "Urdu",
    "uz": "Uzbek", "vi": "Vietnamese", "yue": "Cantonese", "zh": "Chinese",
}
RTL_LANGS = {"ar", "fa", "he", "ur", "ckb", "kmr"}

PACK_FEATURES = {
    "fa": {"recommended": True, "tier": "essential", "note_en": "Zapformer v10 — the highest-quality official Persian pack.", "note_fa": "Zapformer v10 — باکیفیت‌ترین پک رسمی فارسی."},
    "en-fa": {"recommended": True, "tier": "essential", "note_en": "Best choice for mixed Persian–English speech (code-switching).", "note_fa": "بهترین انتخاب برای گفتار ترکیبی فارسی–انگلیسی."},
    "en-es-it-pt": {"recommended": True, "tier": "essential", "note_en": "English + Romance languages in one pack.", "note_fa": "انگلیسی و زبان‌های رومی‌تبار در یک پک."},
    "en-ru-uk": {"recommended": False, "tier": "standard", "note_en": "English + Russian + Ukrainian.", "note_fa": "انگلیسی + روسی + اوکراینی."},
    "ar": {"recommended": False, "tier": "standard", "note_en": "Modern Standard Arabic.", "note_fa": "عربی فصحی."},
    "tr-az": {"recommended": False, "tier": "standard", "note_en": "Turkish + Azerbaijani.", "note_fa": "ترکیه‌ای + آذربایجانی."},
}


def fetch_json(url: str):
    req = urllib.request.Request(url, headers={"User-Agent": "avaflow-catalog/1.0"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.loads(r.read().decode("utf-8"))


def hf_tree(repo: str, path: str) -> list[dict]:
    return fetch_json(f"https://huggingface.co/api/models/{repo}/tree/main/{path}")


def resolve_url(repo: str, path: str) -> str:
    return f"https://huggingface.co/{repo}/resolve/main/{path}"


def parse_pack_id(stem: str) -> list[str]:
    """'en-es-it-pt' → ['en','es','it','pt']; 'ku' → ['ku']."""
    codes = stem.split("-")
    for c in codes:
        if c not in LANG_DISPLAY:
            raise SystemExit(f"FATAL: unknown language code {c!r} in pack {stem!r}")
    return codes


def main() -> None:
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    # ── 1. HF tree for the official models/ directory ──────────────────
    tree = hf_tree(HF_UPSTREAM, "models")
    files: dict[str, dict] = {}
    for it in tree:
        name = it["path"].split("/")[-1]
        files[name] = {
            "size": it["size"],
            "sha256": (it.get("lfs") or {}).get("oid"),
        }

    # ── 2. upstream manifest → architecture + cross-check hashes ──────
    manifest = fetch_json(f"https://huggingface.co/{HF_UPSTREAM}/raw/main/checkpoints/manifest.json")
    arch_by_file: dict[str, dict] = {}
    for entry in manifest:
        name = entry["model"]
        if name in files:
            arch_by_file[name] = entry
            rt = entry.get("runtime_sha256")
            hf_sha = files[name]["sha256"]
            if rt and hf_sha and rt != hf_sha:
                raise SystemExit(
                    f"FATAL: hash mismatch for {name}: upstream runtime_sha256={rt} vs HF lfs oid={hf_sha}"
                )

    # ── 3. build the official pack list ────────────────────────────────
    packs = []
    tzf_names = sorted(n for n in files if n.endswith(".tzf.gz"))
    for name in tzf_names:
        stem = name[: -len(".tzf.gz")]
        codes = parse_pack_id(stem)
        meta = arch_by_file.get(name, {})
        feats = PACK_FEATURES.get(stem, {"recommended": False, "tier": "standard",
                                         "note_en": "", "note_fa": ""})
        packs.append({
            "id": stem,
            "kind": "language-pack",
            "file": name,
            "languages": codes,
            "display_names": {"en": " + ".join(LANG_DISPLAY[c] for c in codes),
                              "fa": " + ".join(c for c in codes)},
            "architecture": meta.get("architecture", "unknown"),
            "rtl": any(c in RTL_LANGS for c in codes),
            "size_bytes": files[name]["size"],
            "sha256": files[name]["sha256"],
            "url": resolve_url(HF_UPSTREAM, f"models/{name}"),
            "license": "Apache-2.0",
            "source": HF_UPSTREAM,
            "optional": False,
            "recommended": feats["recommended"],
            "tier": feats["tier"],
            "notes": {"en": feats["note_en"], "fa": feats["note_fa"]},
        })

    if len(packs) != MIN_LANG_PACKS:
        raise SystemExit(f"FATAL: expected {MIN_LANG_PACKS} official packs, found {len(packs)}")

    # ── 4. companion modules ───────────────────────────────────────────
    companions_spec = [
        ("silero_vad.onnx.gz", "vad", "Silero VAD", "Voice activity detection & end-of-turn.", "MIT",
         HF_UPSTREAM, True),
        ("tinylid.bin.gz", "lid", "TinyLID", "78-language spoken-language identification.", "Apache-2.0",
         HF_UPSTREAM, True),
        ("tinypar.tpar.gz", "paragrapher", "TinyPar", "Automatic punctuation & paragraph restoration.", "Apache-2.0",
         HF_UPSTREAM, False),
    ]
    for name, kind, label, desc, lic, src, recommended in companions_spec:
        if name not in files:
            raise SystemExit(f"FATAL: companion {name} missing from upstream repo")
        for suffix in (".onnx.gz", ".bin.gz", ".tpar.gz"):
            if name.endswith(suffix):
                stem = name[: -len(suffix)]
                break
        else:
            stem = name.rsplit(".", 1)[0]
        packs.append({
            "id": stem,
            "kind": kind,
            "file": name,
            "languages": [],
            "display_names": {"en": label, "fa": label},
            "architecture": "onnx" if kind == "vad" else "tinyasr",
            "rtl": False,
            "size_bytes": files[name]["size"],
            "sha256": files[name]["sha256"],
            "url": resolve_url(src, f"models/{name}" if src == HF_UPSTREAM else name),  # noqa: plain name only for external repos
            "license": lic,
            "source": src,
            "optional": False,
            "recommended": recommended,
            "tier": "companion",
            "notes": {"en": desc, "fa": desc},
        })

    # ── 5. optional community packs (GPL-3.0, on-demand only) ─────────
    for repo, tzf, label in [
        (SHENAVA_V16, "shenava-rizeh-v1.6.tzf", "Shenava Rizeh v1.6"),
        (SHENAVA_V15, "shenava-rizeh-v1.5.tzf", "Shenava Rizeh v1.5"),
    ]:
        tree2 = hf_tree(repo, "")
        hit = next((it for it in tree2 if it["path"] == tzf), None)
        if hit is None:
            raise SystemExit(f"FATAL: {tzf} missing in {repo}")
        packs.append({
            "id": tzf[:-4],
            "kind": "language-pack",
            "file": tzf,
            "languages": ["fa"],
            "display_names": {"en": f"{label} (community, Persian)", "fa": f"{label} (پک جامعه، فارسی)"},
            "architecture": "tinyasr",
            "rtl": True,
            "size_bytes": hit["size"],
            "sha256": (hit.get("lfs") or {}).get("oid"),
            "url": resolve_url(repo, tzf),
            "license": "GPL-3.0",
            "source": repo,
            "optional": True,
            "recommended": False,
            "tier": "community",
            "notes": {
                "en": "Optional Persian-enhanced community pack. GPL-3.0 — downloaded on demand only; never bundled with AvaFlow.",
                "fa": "پک اختیاری بهبودیافتهٔ فارسی. GPL-3.0 — فقط با دانلود درخواستی کاربر؛ هرگز همراه اپ توزیع نمی‌شود.",
            },
        })

    # ── 6. validate everything ─────────────────────────────────────────
    sha_re = re.compile(r"^[0-9a-f]{64}$")
    for p in packs:
        if not p["sha256"] or not sha_re.match(p["sha256"]):
            raise SystemExit(f"FATAL: bad sha256 for {p['id']}: {p['sha256']!r}")
        if p["size_bytes"] <= 0:
            raise SystemExit(f"FATAL: bad size for {p['id']}")
        if not p["url"].startswith("https://"):
            raise SystemExit(f"FATAL: bad url for {p['id']}")

    catalog = {
        "schema_version": SCHEMA_VERSION,
        "generated_at": now,
        "engine": {
            "repo": f"https://github.com/{ENGINE_REPO}",
            "min_commit": ENGINE_MIN_COMMIT,
            "license": "Apache-2.0",
            "note": "Pinned >= ded454f (first Apache-2.0 revision). AvaFlow builds against upstream main with the Zapformer streaming fixes (>= 388ffb2); no engine code is copied into AvaFlow.",
        },
        "catalog_refresh_url": f"https://raw.githubusercontent.com/{os.environ.get('AVAFLOW_REPO', 'avaflow-app/avaflow')}/main/catalog/models.json",
        "upstream_repo": f"https://huggingface.co/{HF_UPSTREAM}",
        "packs": packs,
    }

    out = Path(__file__).resolve().parent.parent / "catalog" / "models.json"
    out.write_text(json.dumps(catalog, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    langs = sorted({c for p in packs if p["kind"] == "language-pack" for c in p["languages"] if not p["optional"]})
    print(f"OK: wrote {out}")
    print(f"    official language packs : {len(tzf_names)}")
    print(f"    companions              : 3 (silero_vad, tinylid, tinypar)")
    print(f"    optional community packs: {len(packs) - len(tzf_names) - 3}")
    print(f"    languages covered       : {len(langs)} → {' '.join(langs)}")
    total_mb = sum(p["size_bytes"] for p in packs) / 1e6
    print(f"    total download size     : {total_mb:.0f} MB")


if __name__ == "__main__":
    main()
