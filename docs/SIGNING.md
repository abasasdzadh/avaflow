# Signing & Secrets Guide

AvaFlow is built for **zero-paid-account publishing**: every platform produces a working artifact without any Apple Developer Program, Windows code-signing certificate, or Google Play account. This document lists **only the names** of the GitHub repository secrets used by CI — **secret values are never committed, logged, or printed anywhere.**

Secrets are managed with:

```bash
gh secret set <NAME> --body-file <file>   # or --body / stdin
```

## 1. Android release keystore

Generated once during bootstrap with `keytool`, base64-encoded, uploaded to GitHub Secrets, and the local file is deleted immediately afterwards.

| Secret | Purpose |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | Base64 of `avaflow-release.jks` (decoded by CI into the Gradle signing step) |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Key alias inside the keystore |
| `ANDROID_KEY_PASSWORD` | Key password |

- **Why it matters:** the same keystore must sign every future release, otherwise Android refuses to update an installed APK in place.
- **Fork fallback:** if these secrets are absent, `release.yml` gracefully falls back to a **debug-signed APK** (installable, but updates require uninstall/reinstall).
- **Play Store later:** if you ever publish to Google Play, reuse the *same* keystore — no new generation needed.

## 2. Tauri desktop auto-updater (minisign)

Generated once with `cargo tauri signer generate` so the in-app updater can verify `latest.json`-referenced installers.

| Secret | Purpose |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | Minisign private key (base64 or raw, passed to the build env) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Password protecting that private key |

- Only the **public** key is committed, inside `src-tauri/tauri.conf.json` → `bundle.createUpdaterArtifacts` + `updater.pubkey`.

## 3. Windows (optional, future)

| Secret | Purpose |
|---|---|
| `WINDOWS_CERTIFICATE` | Base64 `.pfx` code-signing certificate |
| `WINDOWS_CERTIFICATE_PASSWORD` | Its password |

- **Default behavior:** unsigned `.msi` (WiX) and `.exe` (NSIS) installers. SmartScreen may show a warning — click *More info → Run anyway*.
- If the two secrets exist, CI signs the installers automatically.

## 4. macOS (optional, future)

| Secret | Purpose |
|---|---|
| `APPLE_CERTIFICATE` | Base64 `.p12` Developer ID certificate |
| `APPLE_CERTIFICATE_PASSWORD` | Its password |
| `APPLE_ID` / `APPLE_PASSWORD` / `APPLE_TEAM_ID` | Notarization credentials |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: …` |

- **Default behavior:** **ad-hoc signing (`-`)** universal + per-arch `.dmg`. First launch requires *System Settings → Privacy & Security → Open Anyway*.
- If the secrets exist, CI signs and notarizes automatically.

## 5. iOS (optional, future)

| Secret | Purpose |
|---|---|
| `IOS_CERTIFICATE` | Base64 `.p12` distribution certificate |
| `IOS_PROVISIONING_PROFILE` | Base64 `.mobileprovision` |
| `IOS_CERTIFICATE_PASSWORD` | p12 password |

- **Default behavior:** an **unsigned `.ipa`** (sideload with AltStore / SideStore / Sideloadly — free 7-day re-sign) plus a **Simulator `.app`** archive. The Keyboard & Share extensions are built inside the same archive.

## Hygiene rules (enforced in CI and `.gitignore`)

1. `*.jks`, `*.keystore`, `*.p12`, `*.pem`, `*.key`, `.env*` are **git-ignored before the first commit**.
2. Secret values are uploaded with `gh secret set --body-file …` and the local temp file is **deleted in the same command**.
3. No secret value is ever echoed, logged, or embedded in workflows — workflows reference only names.
4. If a secret ever leaks: rotate it (new keystore only matters for Android updates — keep it safe!), re-upload via `gh secret set`, and revoke the old material.
