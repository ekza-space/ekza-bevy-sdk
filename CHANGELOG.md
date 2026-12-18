# Changelog

## 0.10.0 — 2026-12-19

- Add the portable `face::FaceAnimation` parser, sRGB rasterizer, loop clock
  and command-line preview for `ekza.face.v1`. Requires no optional features.

### Bevy 0.20

- Upgrade the optional Bevy integration to exactly Bevy 0.20.1 (`=0.20.1`) and
  Rust 1.97.1. Model handles, GLB scene labels and HTTP-only consumer features
  are unchanged; a future 0.20 patch cannot be selected implicitly.

### Account library assets

- Read the account library's additive `assets` array (every kind, `/v2/assets`
  item shape, optional `library.reason`). Entries are parsed one at a time:
  unknown kinds, malformed items and kind/identity mismatches are skipped and
  never drop the session. Older registries without the field still connect.
  Every listed revision is kept, so an id pinned at different revisions per
  platform yields the same items as `templates()` over the same entries.
- Add `AccountSession::assets(kind, &selector)`, returning the same
  `assets::StoreAsset` as the typed public catalogue, plus `has_asset(id)` and
  `library_assets()`. New `assets::{LibraryAsset, LibraryReason,
  library_templates, deserialize_library_assets}`. Avatar `items`, `has(slug)`,
  `StoreAsset`, `AccountCredential` and every persisted format are unchanged.
- `account_pair` prints library assets and installable weapons for an optional
  weapon profile argument.
- Sign-out ends the link on the Registry: `AccountSession::disconnect(self)` and
  `AccountClient::disconnect(credential)` send `DELETE /v1/account/session` with
  that link's token from a background thread. They return at once and never fail,
  so an offline sign-out still completes locally. The blocking forms
  `AccountSession::revoke()` and `AccountClient::revoke(&credential)` are bounded
  by `REVOKE_TIMEOUT` (5 s). `2xx` is `Ok`, `401`/`403` is `Unauthorized`, and
  anything else, including `404`/`405` from registries without the endpoint, is
  `Unavailable`. A credential for another registry or game is refused before its
  token is sent.
- `AccountSession::has_asset` also accepts a bare Studio asset UUID (any letter
  case), matched against the `<uuid>` of `ekza:<kind>:<uuid>` ids of any kind,
  the same two forms the Registry claim route takes. Canonical ids still match
  exactly; a bare UUID used to return `false`.
- Keep the licence's credit line: `StoreAsset::attribution` and
  `StoreAvatar::attribution` (`license.attribution` from `/v2/assets`,
  `/v2/avatars` and the account library; `None` when blank or from the legacy
  `/v1/avatars` feed, which folds it into `author`). Plus
  `CatalogV2License::credit()`. Optional and skipped when `None`, so persisted
  store files stay compatible in both directions. Code that builds these
  structs with a literal must add `attribution: None`.

## 0.9.0

- Upgrade the optional Bevy integration to Bevy 0.19.1 and Rust 1.95.0. Model handles use `WorldAsset`; GLB scene labels remain unchanged.
- Preserve the 0.8 account, catalogue, verified cache, avatar and weapon lifecycle APIs. HTTP-only consumers still opt out of Bevy.


## 0.8.0 — typed approved assets

- Add `/v2/assets` discovery with explicit avatar/weapon kinds and strict canonical
  identities. Existing avatar DTOs, APIs and identity validation stay compatible.
- Add a reusable free-asset store with exact game/profile approval, bounded
  SHA-256 verified download, game-specific validation, atomic installation and
  cache metadata isolated by registry origin, kind and selector.
- Preserve known catalogue eligibility on outages or malformed responses; a
  healthy empty catalogue clears eligibility without deleting cached files.
  Weapon IDs retain the existing handheld pilot's source/content hash algorithm.
- Cover typed approval failures, live HTTP downloads, corruption, validator
  rejection, offline reuse, withdrawal and content revision replacement.

## 0.7.0 — persistent account connections

- Add explicit backend/project-scoped account credentials with atomic private
  file persistence and fresh server validation on restoration.
- Distinguish revocation from temporary transport failures with `AccountError`
  and `refresh_checked`, preserving the existing string-error methods.
- Cover restart, cross-project refusal, outage retention and revoked sessions
  against a real loopback HTTP server.


## Unreleased — 2026-09-21

- Keep the last complete catalogue on v2 outages, malformed responses, and older
  servers' partial `200 + X-Studio-Status` responses. Fall back to v1 only on v2 404.
- Add loopback HTTP regressions for outages, recovery and legacy compatibility.

## Unreleased

### Added

- License: dual `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in
  `Cargo.toml`). Earlier revisions are offered under the same terms. Registry
  content, Ekza services and the Ekza name are not covered.
- `TRADEMARKS.md`: truthful reference ("uses the Ekza SDK") is free; forks and
  services need their own branding and must not imply official status.

## 0.6.0 — 2026-09-20

### Added

- `account`: connect a game to an Ekza account with no wallet. `AccountClient` starts
  a device flow at `{registry}/v1/account/device`, `AccountFlow` runs it on a worker
  thread and reuses the renderable `passport::pairing::PairingState`, and
  `AccountSession` reads `{registry}/v1/account/library`: the avatars that account
  saved or created and that are approved for this game, as `StoreAvatar`s validated
  exactly like the public store. `AccountSession::refresh` re-reads it after the
  player saved something in the browser. The device code and the token stay in
  memory and have no `Debug`. The token is not an entitlement; admission stays the
  game server's decision.
- `examples/account_pair`: engine-free CLI that connects an account and lists the
  library for a project and rendition selector.

## 0.5.0 — 2026-09-19

### Added

- The unified catalogue `GET {registry}/v2/avatars`: `RegistryClient::catalog_v2`,
  `catalog::CatalogV2Avatar` and `store::templates_v2`. It carries on-chain templates
  and avatars published through Ekza Studio in one shape, already narrowed to what a
  project approved. `AvatarStore::refresh` prefers it and falls back to `/v1/avatars`
  for a registry that does not serve it yet.
- `StoreAvatar::free`: true only when the registry marked the avatar `"free"`. The
  boundary still pins the exact rendition (the slug is a hash of identity and
  rendition), but a game may admit it with no ownership proof. A missing or unknown
  access value is treated as owned. Persisted store documents from 0.4 load as owned.

### Changed

- `passport::validate_avatar_id` accepts a second identity scheme,
  `ekza:avatar:<uuid>`, next to `solana:devnet:avatar-data:<PDA>`. Studio avatars
  have no chain record. `passport::valid_uuid` is public.

## 0.4.1 — 2026-09-18

### Added

- `passport::pairing::PairingFlow`: non-blocking wallet pairing for a game
  loop. The device flow runs on a worker thread; the UI polls a renderable
  `PairingState` (code and link to show, connected, failed) and collects the
  `NativeSession` once. Secrets never appear in the state. Dropping the handle
  cancels the attempt.
- `passport::pairing::open_in_browser`: opens the approval page in the default
  browser on desktop, only for HTTPS or explicit-localhost links.
- `examples/passport_pair`: engine-free CLI that pairs a wallet, lists the
  avatars it owns for a project selector and optionally installs them through
  `AvatarStore`. Doubles as an integration probe against any passport.

## 0.4.0 — 2026-09-18

The SDK now delivers the whole Ekza avatar catalogue to a game instead of a
hard-coded five-character manifest.

### Added

- `catalog`: unified `EkzaAvatar` over the free library
  (`/library/avatars`), the approved registry (`/v1/avatars`, including
  `projectSupport`) and the passport catalogue (`/api/passport/catalog`);
  `merge_avatars`, deterministic `slug()`, rendition selection helpers.
- `registry` (`http`): `RegistryClient` (paginated library, catalogue,
  resolve) and `PassportCatalogClient`. HTTPS only, loopback `http://`
  allowed for development, bounded JSON reads.
- `cache` (`http`): `AssetCache` — content-addressed, atomic, verified by
  declared size, SHA-256 and GLB envelope; thumbnails sniffed for their real
  container (`png`/`jpg`/`webp`).
- `roster`: `Roster`/`RosterEntry` manifest that is a strict superset of the
  Omoba `avatars/manifest.json` contract, plus `roster::sync::sync_roster`
  (`http`) that stages `avatars/<slug>.glb` and thumbnails and merges the
  manifest without overriding entries a game shipped by hand.
- `store`: runtime avatar store for a live game. `templates` keeps the
  registry templates approved for a `SupportSelector`; `AvatarStore` (`http`)
  refreshes and persists that catalogue for offline starts and installs one
  rendition on demand after size, SHA-256, GLB and a game-supplied validator
  pass. This is how a purchase made while the game is installed reaches its
  owner and every other player in the match.
- `passport::protected_slug` / `is_protected_slug`: the single
  `ekza-<sha256>` name of a paid rendition. `roster::sync` now stages
  passport-bound entries under it, so a game server can recompute the slug from
  a consumed ticket without any pre-synced manifest.
- `passport::client::NativeSession::from_parts` for hosts that pair through
  their own UI.
- `passport::SupportSelector`, `validate_project_support`,
  `ProtectedAvatar::validate_for` / `validate_bytes_for` for consumers other
  than Omoba.
- `passport::client` (`http`): native `PassportClient` (pairing, library,
  tickets, consume, verified download) generalized from the first Omoba
  integration, parameterized by project id.
- `bevy::EkzaRosterCatalog` / `load_roster_catalog` / `load_roster`.
- `examples/registry_sync`: CLI that fills any asset root from the public
  feeds (`--project`, `--platform/--profile`, `--approved-only`, `--prune`,
  `--offline-catalog`, `--dry-run`).
- Test fixtures captured from the real registry/passport payload shapes.

### Changed

- HTTP uses `rustls` (`reqwest` without default features): no system OpenSSL
  on Linux or mobile consumers.

- Features: `http` (reqwest with rustls + sha2) is new; `bevy` now implies
  `http`. `default = ["http", "bevy"]`. reqwest no longer pulls OpenSSL.
- `serde_json` is a regular dependency (roster I/O).

### Unchanged

- `EkzaCharacter`, `BUILTIN_MODEL_MANIFEST`, `validation`, the original
  `passport` types and `validate_omoba_support` keep their signatures, so
  Omoba's `shared`, `server` and `omoba-passport` crates build against this
  revision without changes.
