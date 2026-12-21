# Cinder: design

Cinder is a Minecraft Java Edition client mod (Fabric) and a desktop launcher (Tauri). The launcher installs and starts the game with the client already set up, and the client adds in-game features.

## Intent

A branded setup of our own, so players install one app and get a Minecraft with our features. Not a fork of Minecraft: the client is a Fabric mod, the launcher downloads the game from Mojang.

## Goals

- Target Minecraft 1.21.4 first (Java 21). Version handling stays data-driven so later versions are an addition, not a rewrite.
- Client: module system with an in-game menu (Right Shift) to toggle modules. First modules: HUD (FPS, CPS, keystrokes), zoom, fullbright. Settings persist to a JSON file.
- Launcher: reads Mojang's version manifest, downloads and hash-verifies the game, libraries and assets, installs Fabric Loader, installs the Cinder client jar, provides a matching Java runtime, launches the game and streams logs.
- Accounts: Microsoft sign-in (real path) plus an Offline account for testing.
- Looks like one product: a single visual identity (charcoal and ember orange) shared by the client menu, HUD and launcher.
- Smooth on old hardware. The reference machine is a 2013 Surface Pro 1. The client's own drawing stays under a fixed per-frame cost, has a low-end mode that turns animations off, and the launcher installs proven performance mods (installed from their official downloads, not bundled).

## Non-goals

- No redistribution of Mojang files. Everything game-related is downloaded from Mojang.
- No anti-cheat bypassing or features that give unfair advantage on servers that forbid them.
- No Bedrock support.
- Not a full mod manager in v1.

## Constraints

- Microsoft sign-in needs our own Azure app registration, approved by Mojang for the Minecraft services API. Until then only the Offline account works end to end.
- Offline accounts have a UUID derived from the username. They work in singleplayer and on servers with `online-mode=false`. They are a testing tool, off by default, enabled in settings.
- Fabric on 1.21.4 uses the remapped toolchain (Loom, intermediary). Exact Fabric Loader and Fabric API versions are verified from Fabric's meta endpoints before pinning.
- Commits are authored as yazoniplay. One focused change per commit, pushed straight to main.

## Approaches considered

1. Fabric mod plus separate Tauri launcher (chosen). Smallest surface to maintain, works with the Fabric ecosystem, and the two pieces ship independently.
2. Fork of vanilla via decompiled source. Full control but re-patching every version and redistribution limits make it a poor fit.
3. Launcher only, using existing mods. Faster, but there is no Cinder-specific in-game experience.

## Repository

One repository, `Cinder-Client`. The Fabric mod is at the root; the Tauri launcher lives in `launcher/` (see `docs/launcher/design.md`).

## Build order

1. Client mod skeleton that loads on 1.21.4 and shows a menu.
2. First modules (HUD, zoom, fullbright) and the JSON config.
3. Launcher: vanilla download and launch with the Offline account.
4. Launcher: Fabric install and Cinder client install.
5. Launcher: Microsoft sign-in once the Azure app is approved.

## Left to the builder

- Package and mod id naming (`cinder`), versioning scheme, release feed layout for the client jar.
- Launcher UI details within the sidebar layout (Play, Settings, Logs, account switcher, version selector).
