---
type: object
cluster: fork-identity
universe: live
status: verified
verified: 2026-12-08 @ 4624c3aa
entity: platform/
description: com.flectar.mail and other IDs, update channels, signing
---

# app-identifiers

The machine-side identity: bundle and package IDs, data folders, keyring service names, OAuth registrations, servers and signing identities. `TRADEMARKS.md` requires a distributed fork to replace them.

## Why this shape

These strings tie installs, stored data and sign-ins to Flectar. If the fork kept them, it would collide with an installed Flectar Mail: same data folder and keychain entries, and the same store listing. It would also send users' sign-ins and settings to Flectar's own registrations and servers.

## Shape: the rename checklist

| What | Where | Count / cite |
|---|---|---|
| `com.flectar.mail` | 96 tracked files: `scripts/` 21, Android Java packages 21+, `platform/android/src` 7, `src/` 5+, iOS 4, `resources/` 3, Flatpak manifests | `git grep -l 'com\.flectar\.mail'` |
| Android | `platform/android/gradle/app/build.gradle.kts:9` (namespace), `:13` (applicationId), Java package dirs `.../java/com/flectar/mail` | |
| iOS | `platform/ios/project.yml:3` (`bundleIdPrefix`), `:7` (`PRODUCT_BUNDLE_IDENTIFIER`), `:25` (BG task id) | |
| macOS | `platform/macos/Info.plist.in:12` (bundle id), `:27` (mailto scheme), `platform/macos/com.flectar.mail.login.plist` | |
| Windows | `platform/windows/msix/AppxManifest.xml.in:20` (Publisher), `platform/windows/installer.iss` | |
| Linux | `packaging/flatpak/com.flectar.mail.yml`, `packaging/flathub/com.flectar.mail.yml`, `resources/com.flectar.mail.desktop`, `resources/debian`, `resources/rpm` | |
| OpenHarmony | bundle name set by `platform/ohos/scripts/build-hap.sh:330` | |
| Data and cache folders | `crates/flectar-mail-core/src/config.rs:30`–`31` (`…/flectar-mail`) | **moves user data** |
| Keyring service | `crates/flectar-mail-core/src/accounts/credentials/system.rs:15` (`"flectar-mail"`) | **moves saved passwords and tokens** |
| OAuth redirect scheme | `com.flectar.mail.oauth://` (`crates/flectar-mail-core/src/oauth/redirect.rs:256` tests show it) | |
| OAuth client registrations | build-time env `FLECTAR_*_CLIENT_ID` read in `crates/flectar-mail-core/build.rs:6`–`24`, used in `crates/flectar-mail-core/src/oauth/providers.rs:186`–`196` | the fork needs **its own** Google and Microsoft app registrations |
| Flectar Mail Sync server | `crates/flectar-mail-core/src/device_sync/mod.rs:43` (`https://mail-sync.flectar.com`) | a paid Flectar service: point it elsewhere or turn it off |
| Update channel | `src/updates.rs:338` (GitHub releases API for `flectar/mail`), `src/updates.rs:340` | |
| Agent endpoint and MCP name | `src/agents/endpoint.rs:12` (`com.flectar.mail-{}-agents`), `src/agents/settings.rs:23` | |
| Sieve script name | `crates/flectar-mail-core/src/sieve/script.rs:17` (written to users' servers) | |
| Signing | `platform/android/app-signing-certificate.pem`, `.sha256`, `play-upload-certificate.sha256`; `scripts/*signing*`, `scripts/verify-android-keystore.sh`; MSIX publisher | replace them with your own; Flectar's private keys aren't in the repo |

## Connected to

- **owns:** nothing
- **owned-by:** `TRADEMARKS.md`
- **joins:** [brand-assets](brand-assets.md); [device-sync](../engine/device-sync.md) (server URL); [account](../engine/account.md) (OAuth sign-in); [agent-access](../engine/agent-access.md) (endpoint name)
- **looks-like-but-is-not:** `FLECTAR_*` env var *names* are only build plumbing; what matters is the client-ID values you put in them

## If you change this

- **Hits:** data folders and keyring entries. An existing install loses its accounts unless you migrate, which doesn't matter for a fresh fork. Also: OAuth sign-in (redirect URIs must match the new registration), every platform build script and verifier that hardcodes the ID (`scripts/verify-android-*.py`, `scripts/test-*`), and store listings.
- **Does not hit:** the Slint UI or the bridge's logic. The MCP `args` in `src/agents/settings.rs:529` do embed the Flatpak ID, though.

## Surfaces

| Surface | Role |
|---|---|
| OS (install, keychain, data folder) | keys on it |
| Google / Microsoft OAuth | checks redirect and client ID |
| Flectar servers | receive sync and update traffic until changed |

## See

- Source: `TRADEMARKS.md`, `crates/flectar-mail-core/src/config.rs`, `crates/flectar-mail-core/src/oauth/providers.rs`
