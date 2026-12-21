# Cinder Launcher: design

A desktop launcher for Cinder Client (Minecraft Java Edition). It manages game instances, accounts, mods and profiles, installs the Cinder client, and launches the game. Later phases add friends and chat.

Lives in the \`launcher/\` folder of the \`Cinder-Client\` repository, next to the Fabric mod. Visual identity is shared with it: charcoal surfaces, one ember-orange accent.

## Intent

One app a player installs to get a polished, fast Minecraft setup with the Cinder client. The look should feel like one product, and it must stay smooth on a 2013 Surface Pro 1 (dual-core i5, Intel HD 4000, 4 GB RAM, Windows 10).

## Goals

- Instances: isolated game folders, each with a Minecraft version, a loader and its own mods and settings. Create, rename, duplicate, delete.
- Profiles: saved loadouts (mod set, Java memory, launch options) that can be applied to an instance and shared as a file.
- Accounts: Offline test account, then Microsoft sign-in with multiple accounts.
- Mods: browse, install, update and remove from Modrinth and CurseForge, with dependency handling.
- Play flow: downloads and hash-verifies the game, libraries, assets and a Java runtime, installs Fabric and the Cinder client, launches the game, and streams logs.
- Settings, then friends and chat.
- Genuinely good UI, built from typography, layout, spacing, game art and one accent colour.

## Non-goals

- No redistribution of Mojang files; everything game-related is downloaded from Mojang.
- No chat or friends for Offline accounts (identity cannot be proven).
- No Bedrock support. No Forge or NeoForge support in v1.

## Constraints

- Tauri 2 (Rust backend) with Svelte 5 and TypeScript. Windows 10 or newer is required by the web view; macOS and Linux are later.
- UI performance rules: animate only \`transform\` and \`opacity\`; no \`backdrop-filter\`, no large blurred shadows, no full-window gradients redrawn per frame; images pre-sized; long lists virtualised; no animation when low-end mode is on.
- Colours: \`#14110F\` base, \`#1E1A17\` surface, \`#FF6A1F\` accent. One typeface family with at most three weights, bundled locally (no web fonts fetched at runtime).
- Modrinth: public API at \`https://api.modrinth.com/v2\`, requests carry a descriptive \`User-Agent\`.
- CurseForge: API at \`https://api.curseforge.com/v1\` needs an API key. The key must not ship inside the app. It lives in a small proxy (Supabase edge function) that the launcher calls. Mods whose authors disable third-party downloads return no download URL; the launcher shows "Download on CurseForge" and opens the page instead.
- Microsoft sign-in needs our own Azure app registration approved by Mojang. Offline accounts are off by default and enabled in settings, for local testing only.
- Chat and friends use Supabase (auth, Postgres with row-level security, realtime). Identity is proven by exchanging a Minecraft access token for a Supabase session in an edge function.
- Commits are authored as yazoniplay, one focused change per commit, pushed straight to main, no branches. No tool or assistant names in commits or docs.

## Approaches considered

1. Tauri with Svelte (chosen): small installer, no extra browser runtime, fast startup, Rust is a good fit for parallel hashing and downloading.
2. Electron: easier ecosystem, but a bundled Chromium costs 150 MB or more of RAM, a bad fit for 4 GB machines.
3. JavaFX or Compose: same language as the game, but harder to reach a standout visual design.

## Phases

1. Launcher core: shell, theme, instances, Offline account, Play, logs, settings, installer.
2. Mods and profiles: Modrinth, CurseForge via proxy, dependency resolution, profiles, performance mods preinstalled.
3. Microsoft sign-in and multiple accounts.
4. Friends, presence and chat.

Each phase ends in a working launcher.

## Background artwork

The launcher background uses the community Minecraft Java shader screenshot [Golden Sunbeams Through Tall Spruce Trees](https://wallpapers.9minecraft.net/golden-sunbeams-through-tall-spruce-trees/), served from 9Minecraft's image CDN. The website uses that screenshot in its hero and closing section, and [Misty Jungle River at Sunset](https://wallpapers.9minecraft.net/misty-jungle-river-at-sunset-2/) in its feature and manifesto sections. These are external community images, not original Cinder artwork.

## Left to the builder

- Exact component structure inside the Svelte app, icon set (one consistent set), and installer settings.
- Exact URLs for Mojang's Java runtime index and Fabric's profile endpoint, verified at build time.