# Launcher Phase 1: Core Implementation Plan

> **For agentic workers:** Implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Tauri launcher that creates instances, signs in an Offline account, downloads and launches Minecraft 1.21.4 with Fabric and the Cinder client, shows logs, and has settings, with the full UI shell.

**Architecture:** A Rust core crate `cinder-core` (`launcher/core/src/*`, its own crate in a Cargo workspace with the app crate `launcher/src-tauri`) with no UI dependencies, unit-tested against recorded fixtures, exposed to a Svelte frontend through a small set of Tauri commands and events. The frontend holds no business logic beyond view state.

**Tech Stack:** Tauri 2, SvelteKit in SPA mode (static adapter), Rust (tokio, reqwest, serde, sha1, zip), Svelte 5, Vite, TypeScript, Vitest, wiremock for HTTP tests.

**Spec:** `docs/launcher/design.md`. Phases 2 to 4 (mods, Microsoft sign-in, friends and chat) are separate plans.

## Global Constraints

- Minecraft `1.21.4` first; versions come from Mojang's manifest so others can be added later. Java `21`.
- Windows 10 or newer; build and test on `windows-latest` in CI.
- UI performance rules: animate only `transform` and `opacity`; no `backdrop-filter`; no large blurred shadows; long lists virtualised; no animation when low-end mode is on (default on).
- Colours `#14110F` base, `#1E1A17` surface, `#FF6A1F` accent; one bundled typeface family, at most three weights; 4 px radius; 8 px spacing grid; one consistent icon set.
- No placeholder pages: a sidebar entry exists only once its page works.
- Offline account is off by default and enabled in Settings. It never unlocks chat or friends.
- Downloads are hash-verified (SHA-1 from Mojang metadata); a mismatch deletes the file and fails the install.
- Commits authored as yazoniplay, one focused change per commit, pushed to main, no branches. No tool or assistant names in commits, code or docs.

## Review Focus

- Network drops mid-download: partial file is not trusted; the next run re-downloads it.
- Username with spaces, symbols or over 16 characters for the Offline account: rejected with a clear message.
- Instance names with illegal path characters or duplicates: sanitised or rejected, never written outside the instances folder.
- Library rules for another OS or architecture are excluded; natives extract only on the matching OS.
- Game exits with a non-zero code or crashes at startup: the Play button recovers and the log stays visible.
- Disk full or no write permission in the game folder: a readable error, no corrupted instance.

---

### Task 1: Scaffold and CI

**Files:** Create the Tauri 2 + Svelte + TypeScript project inside `launcher/` (`launcher/package.json`, `launcher/src-tauri/`, `launcher/src/`, `launcher/vite.config.ts`), `.github/workflows/launcher.yml` (runs only when `launcher/**` changes; the mod workflow ignores `launcher/**`), and a README section.

- [ ] **Step 1: Scaffold with `npm create tauri-app@latest` (Svelte, TypeScript), app id `dev.cinder.launcher`, product name `Cinder`.**
- [ ] **Step 2: Add a Rust test `core::tests::it_runs` (asserts `1 + 1 == 2`) and a Vitest test; wire both into CI** on `windows-latest`: `npm ci`, `npm test`, `cargo test --manifest-path src-tauri/Cargo.toml`, `npm run tauri build`; upload the installer as an artifact.
- [ ] **Step 3: Push; expect a green run. Commit** `Scaffold Tauri and Svelte app`, then `Add CI build`.

### Task 2: Design tokens and app shell

**Files:** Create `launcher/src/lib/theme.css` (tokens from Global Constraints), `launcher/src/lib/Sidebar.svelte`, `launcher/src/lib/Shell.svelte`; bundle the typeface in `launcher/src/assets/fonts/`.

**Produces:** CSS variables `--bg`, `--surface`, `--accent`, `--radius`, `--space-1..6`; a `Shell` with a left sidebar and content slot.

- [ ] **Step 1: Write a Vitest component test** that `Sidebar` renders only the entries passed to it and marks the active one.
- [ ] **Step 2: Implement; run tests.**
- [ ] **Step 3: Visual check on the Surface (needs the device):** window opens in under 2 seconds and idles at near-zero CPU. **Commit** `Add theme tokens and app shell`.

### Task 3: Mojang version manifest

**Files:** Create `launcher/core/src/manifest.rs`; Test: fixtures in `launcher/core/tests/fixtures/version_manifest_v2.json`.

**Produces:** `pub async fn fetch_manifest(base: &str) -> Result<Manifest, Error>`; `Manifest::find(&self, id: &str) -> Option<&VersionRef>` where `VersionRef { id: String, url: String, sha1: String }`.

- [ ] **Step 1: Tests** (wiremock serving the fixture): `finds_1_21_4`, `unknown_version_is_none`, `malformed_json_is_error_not_panic`.
- [ ] **Step 2: Implement with serde.** Verify the real manifest URL (`piston-meta.mojang.com`) at build time. **Commit** `Add version manifest client`.

### Task 4: Version JSON and library rules

**Files:** Create `launcher/core/src/version.rs`; fixture `1.21.4.json` from Mojang.

**Produces:** `pub fn resolve_libraries(v: &VersionJson, os: Os, arch: Arch) -> Vec<Library>`; `Library { name: String, path: String, url: String, sha1: String, size: u64, native: bool }`.

- [ ] **Step 1: Tests:** `windows_x64_includes_lwjgl_natives_windows`, `linux_only_library_is_excluded_on_windows`, `libraries_have_unique_paths`.
- [ ] **Step 2: Implement rule evaluation (`os.name`, `os.arch`, allow/disallow order).** **Commit** `Add library rule resolution`.

### Task 5: Verified parallel downloader

**Files:** Create `launcher/core/src/download.rs`.

**Produces:** `pub async fn download_all(items: Vec<DownloadItem>, concurrency: usize, progress: impl Fn(Progress) + Send + Sync) -> Result<(), Error>` with `DownloadItem { url, dest: PathBuf, sha1: String, size: u64 }`.

- [ ] **Step 1: Tests (wiremock):** `skips_existing_file_with_matching_sha1`, `redownloads_file_with_wrong_sha1`, `hash_mismatch_from_server_fails_and_leaves_no_file`, `truncated_response_fails_and_leaves_no_file`, `progress_reports_bytes_and_total`.
- [ ] **Step 2: Implement:** stream to `<dest>.part`, hash while writing, rename on success. Default concurrency 6 (4 when low-end mode is on). **Commit** `Add verified downloader`.

### Task 6: Assets and Java runtime

**Files:** Create `launcher/core/src/assets.rs`, `launcher/core/src/java.rs`.

**Produces:** `pub fn asset_items(index: &AssetIndex, assets_dir: &Path) -> Vec<DownloadItem>`; `pub async fn ensure_java(component: &str, runtimes_dir: &Path, progress) -> Result<PathBuf, Error>` returning the path to `javaw.exe`, using Mojang's runtime index for the version's `javaVersion.component`.

- [ ] **Step 1: Tests:** `asset_object_path_uses_first_two_hash_chars`, `ensure_java_reuses_installed_runtime`.
- [ ] **Step 2: Implement; verify the runtime index URL at build time.** **Commit** `Add assets and Java runtime install`.

### Task 7: Fabric install

**Files:** Create `launcher/core/src/fabric.rs`; fixture of a Fabric profile JSON for 1.21.4.

**Produces:** `pub async fn fetch_fabric_profile(game: &str, loader: &str) -> Result<VersionJson, Error>`; `pub fn merge(base: VersionJson, fabric: VersionJson) -> VersionJson` (libraries appended, main class and arguments from Fabric).

- [ ] **Step 1: Tests:** `merge_uses_fabric_main_class`, `merge_keeps_vanilla_libraries_and_adds_fabric_ones`, `merge_appends_jvm_and_game_arguments`.
- [ ] **Step 2: Implement.** **Commit** `Add Fabric profile merge`.

### Task 8: Launch arguments

**Files:** Create `launcher/core/src/launch.rs`.

**Produces:** `pub fn build_command(v: &VersionJson, ctx: &LaunchContext) -> Command` where `LaunchContext { java: PathBuf, game_dir: PathBuf, assets_dir: PathBuf, libraries_dir: PathBuf, natives_dir: PathBuf, account: LaunchAccount, memory_mb: u32 }`.

- [ ] **Step 1: Tests:** `replaces_all_placeholders` (no `${` left in the arguments), `includes_xmx_from_memory_setting`, `classpath_lists_every_library_and_client_jar_once`, `offline_account_uses_zero_access_token`.
- [ ] **Step 2: Implement argument rules and placeholder substitution.** **Commit** `Add launch command builder`.

### Task 9: Instances

**Files:** Create `launcher/core/src/instances.rs`.

**Produces:** `InstanceStore::new(root: PathBuf)`; methods `create(name, mc_version) -> Result<Instance>`, `list() -> Vec<Instance>`, `rename`, `duplicate`, `delete`; `Instance { id: String, name: String, mc_version: String, loader: Loader, dir: PathBuf }`.

- [ ] **Step 1: Tests (tempdir):** `create_makes_folder_and_persists`, `name_with_path_separators_is_sanitised`, `duplicate_name_is_rejected`, `delete_removes_folder_only_inside_root`, `corrupt_instances_file_is_recovered_not_crash`.
- [ ] **Step 2: Implement with an atomic write of `instances.json`.** **Commit** `Add instance store`.

### Task 10: Offline account

**Files:** Create `launcher/core/src/accounts.rs`.

**Produces:** `pub fn offline_account(name: &str) -> Result<Account, Error>`; `Account { name: String, uuid: String, kind: AccountKind }`. UUID is the version 3 (MD5) UUID of `"OfflinePlayer:" + name`.

- [ ] **Step 1: Tests:** `uuid_is_deterministic`, `uuid_has_version_3_and_rfc4122_variant`, `rejects_names_longer_than_16`, `rejects_spaces_and_symbols`, `accepts_letters_digits_underscore`.
- [ ] **Step 2: Implement.** **Commit** `Add offline account`.

### Task 11: Settings

**Files:** Create `launcher/core/src/settings.rs`.

**Produces:** `Settings { memory_mb: u32, java_path: Option<PathBuf>, low_end_mode: bool, offline_accounts_enabled: bool }` with `load(path)` and `save(path)`. Defaults: `low_end_mode: true`, `offline_accounts_enabled: false`, `memory_mb` 2048, capped at 60 percent of installed RAM.

- [ ] **Step 1: Tests:** `defaults_when_missing`, `corrupt_file_gives_defaults`, `memory_is_capped_to_ram_share`, `round_trip`.
- [ ] **Step 2: Implement. Commit** `Add settings`.

### Task 12: Install and launch pipeline

**Files:** Create `launcher/core/src/pipeline.rs`, `launcher/src-tauri/src/commands.rs` (app crate, thin wrappers over `cinder-core`).

**Produces:** Tauri commands `list_instances`, `create_instance`, `play(instance_id, account_id)`, `list_versions`, `get_settings`, `save_settings`; events `install-progress` (`{stage, done, total}`) and `game-log` (`{line}`), `game-exit` (`{code}`).

- [ ] **Step 1: Test the orchestration with fake downloader and fake process runner:** `play_runs_stages_in_order`, `failed_stage_stops_pipeline_and_reports_stage`, `non_zero_exit_is_reported`.
- [ ] **Step 2: Implement; spawn with a hidden console, stream stdout and stderr line by line.** **Commit** `Add install and launch pipeline`.

### Task 13: Pages

**Files:** Create `launcher/src/pages/Play.svelte`, `Instances.svelte`, `Settings.svelte`, `Logs.svelte`.

- [ ] **Step 1: Component tests:** Play button disabled with no instance or no account; progress bar shows stage names; Settings hides the Offline account section's toggle effects until enabled; Logs appends lines without re-rendering earlier lines.
- [ ] **Step 2: Implement.** Play is the home page: large instance art area, instance and account selectors, one accent Play button, a thin progress bar. Instances is a grid of cards. **Use the frontend design skill for layout and typography decisions and reject templated looks.**
- [ ] **Step 3: Visual and speed check on the Surface (needs the device).** **Commit one page per push.**

### Task 14: Installer and performance pass

- [ ] **Step 1: Produce the NSIS installer in CI; install on the Surface.**
- [ ] **Step 2: Measure:** cold start, idle CPU, memory with the window open, and Play-page animation smoothness. Record the numbers in `docs/launcher/performance.md`; fix anything over budget (start under 2 s, idle CPU under 1 percent, memory under 150 MB).
- [ ] **Step 3: Commit** `Add performance notes`.

---

## Self-review notes

- Spec coverage for Phase 1: instances, Offline account, Play flow, Fabric, logs, settings, UI shell and installer are covered. Cinder client install is added in Phase 2 together with the release feed.
- Unverifiable here: anything needing a display or the Surface. Those steps are marked and must be run on the device.
