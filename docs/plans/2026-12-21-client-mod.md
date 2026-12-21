# Cinder Client Mod Implementation Plan

> **For agentic workers:** Implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Fabric client mod for Minecraft 1.21.4 with a module system, an in-game menu, persistent settings, and the first modules (HUD, zoom, fullbright).

**Architecture:** Pure-Java core (module registry, config, CPS tracking) that is unit-tested without the game, and a thin Minecraft layer (keybind, screen, HUD callback, mixins) on top. Modules are toggled through one `ModuleManager`; every toggle writes through `CinderConfig`.

**Tech Stack:** Java 21, Gradle with Fabric Loom, Fabric Loader, Fabric API, official Mojang mappings, JUnit 5, Gson (bundled with Minecraft).

**Spec:** `docs/design.md`. The launcher is in `launcher/` of the same repository and has its own plan (`docs/launcher/phase-1-launcher-core.md`).

## Global Constraints

- Minecraft `1.21.4`, Java `21`.
- Fabric Loader `>=0.16.9`; Fabric API `0.119.4+1.21.4`; Loom `1.9` or newer. Confirm these on fabricmc.net/develop before pinning, and use the newest stable Loom that builds.
- Mappings: `loom.officialMojangMappings()`. Do not use Yarn.
- Mod id `cinder`, root package `dev.cinder`, client-only (`"environment": "client"`).
- Menu key: Right Shift (`GLFW.GLFW_KEY_RIGHT_SHIFT`), rebindable in Controls.
- Config file: `<game dir>/config/cinder.json`.
- Commits are authored as yazoniplay, one focused change per commit, pushed straight to main, no branches. No tool or assistant names in commit messages, code, or docs.
- No redistribution of Mojang files. No features that give an unfair advantage on servers that forbid them.
- Low-end target: a 2013 Surface Pro 1 (dual-core i5, Intel HD 4000, 4 GB RAM). Everything the client draws must be cheap on that machine.
- Render-path rules: zero object allocations per frame in HUD and menu drawing; no blur, no shaders, no render-to-texture; text strings cached and rebuilt only when their value changes; animations are simple time-based lerps and can be switched off.
- Budget: the whole client HUD costs under 0.2 ms per frame on the target machine. This is measured on the device, not assumed.
- Look: one visual identity across the menu and HUD. Charcoal surfaces (`#14110F`, `#1E1A17`), one ember accent (`#FF6A1F`), one typeface (Minecraft default font, to avoid a font atlas cost), 4 px corner radius drawn with plain fills, consistent 8 px spacing grid. No gradients, glow or drop-shadow stacks.

## Review Focus

- Corrupt or empty `cinder.json` at startup: the game starts with defaults and does not crash.
- `cinder.json` containing a module id that no longer exists: ignored, and not deleted on next save.
- CPS with no clicks in the last second shows `0`, and old clicks drop out of the window.
- Disabling Fullbright or Zoom restores the player's original gamma, FOV and mouse sensitivity exactly.
- Menu key pressed while typing in chat or a text field does not open the menu.
- Low-end mode on: no animations run and the menu still opens, closes and toggles correctly.
- HUD with every module enabled does not allocate per frame (checked with a profiler or allocation counter on the target machine).

---

### Task 1: Project skeleton that builds and loads

**Files:**
- Create: `build.gradle`, `settings.gradle`, `gradle.properties`, `.gitignore`
- Create: `src/main/resources/fabric.mod.json`
- Create: `src/client/java/dev/cinder/CinderClient.java`
- Create: `src/test/java/dev/cinder/SmokeTest.java`
- Modify: `README.md`

**Interfaces:**
- Produces: `public final class CinderClient implements ClientModInitializer`, with `public static final String MOD_ID = "cinder"`.

- [ ] **Step 1: Configure Loom with a split `main`/`client` source set (`loom { splitEnvironmentSourceSets() }`), Java 21 toolchain, Mojang mappings, and the pinned versions from Global Constraints.**
- [ ] **Step 2: Write `fabric.mod.json`** with id `cinder`, entrypoint `dev.cinder.CinderClient` under `client`, `environment: client`, dependencies on `minecraft ~1.21.4`, `java >=21`, `fabricloader >=0.16.9`, `fabric-api *`.
- [ ] **Step 3: Write `SmokeTest.modIdIsCinder()`** asserting `CinderClient.MOD_ID` equals `"cinder"`.
- [ ] **Step 4: Run `./gradlew test`; it fails to compile until `CinderClient` exists.**
- [ ] **Step 5: Implement `CinderClient.onInitializeClient()`** logging one line with the mod id.
- [ ] **Step 6: Run `./gradlew build`; expected `BUILD SUCCESSFUL` and a jar in `build/libs/`.**
- [ ] **Step 7: Commit** `git commit -m "Add Fabric project skeleton"` and push to main.

### Task 2: Module system core

**Files:**
- Create: `src/main/java/dev/cinder/module/CinderModule.java`, `ModuleManager.java`
- Test: `src/test/java/dev/cinder/module/ModuleManagerTest.java`

**Interfaces:**
- Produces:
  - `public abstract class CinderModule { protected CinderModule(String id, String displayName); public String id(); public String displayName(); public boolean isEnabled(); public void setEnabled(boolean enabled); protected void onEnable(); protected void onDisable(); }`
  - `public final class ModuleManager { public void register(CinderModule m); public Optional<CinderModule> get(String id); public List<CinderModule> all(); public void toggle(String id); }`

- [ ] **Step 1: Write tests** in `ModuleManagerTest`: `registerRejectsDuplicateId` (throws `IllegalArgumentException`), `toggleFlipsEnabledAndCallsHooks` (a test module counts `onEnable`/`onDisable` calls, each exactly once per change), `setEnabledToSameValueDoesNotCallHooks`, `allKeepsRegistrationOrder`, `toggleUnknownIdThrows` (throws `IllegalArgumentException`). `all()` returns a live read-only view created once, so render-path callers do not allocate.
- [ ] **Step 2: Run `./gradlew test --tests '*ModuleManagerTest'`; expect compile failure.**
- [ ] **Step 3: Implement `CinderModule` and `ModuleManager`** with a `LinkedHashMap` for ordering.
- [ ] **Step 4: Run the tests; expect all pass.**
- [ ] **Step 5: Commit** `Add module system core` and push.

### Task 3: Config persistence

**Files:**
- Create: `src/main/java/dev/cinder/config/CinderConfig.java`
- Test: `src/test/java/dev/cinder/config/CinderConfigTest.java`

**Interfaces:**
- Consumes: `ModuleManager`, `CinderModule` from Task 2.
- Produces: `public final class CinderConfig { public CinderConfig(Path file); public void load(ModuleManager modules); public void save(ModuleManager modules); }`. File shape: `{"modules": {"<id>": {"enabled": true}}}`.

- [ ] **Step 1: Write tests** (using `@TempDir`): `saveThenLoadRestoresEnabledState`, `loadMissingFileKeepsDefaults`, `loadCorruptFileKeepsDefaultsAndDoesNotThrow`, `loadEmptyFileKeepsDefaults`, `unknownModuleIdsSurviveASaveRoundTrip` (an id with no registered module is still in the file after `load` then `save`).
- [ ] **Step 2: Run the tests; expect compile failure.**
- [ ] **Step 3: Implement with Gson.** Keep unknown entries in a private `JsonObject` and merge them back on save. Write to a temp file and move over the target so a crash cannot leave half a file.
- [ ] **Step 4: Run the tests; expect all pass.**
- [ ] **Step 5: Wire in `CinderClient`:** create the `ModuleManager`, call `load` at startup, and expose `ModuleManager` and a `saveConfig()` via static accessors.
- [ ] **Step 6: Commit** `Add config persistence` and push.

### Task 4: In-game menu and keybind

**Files:**
- Create: `src/client/java/dev/cinder/ui/Theme.java` (colors, spacing and radius constants from Global Constraints), `src/client/java/dev/cinder/ui/Draw.java` (`static void roundedRect(GuiGraphics g, int x, int y, int w, int h, int color)` using plain fills, no allocation), `src/client/java/dev/cinder/ui/Anim.java` (`static float approach(float current, float target, float deltaSeconds, float speed)`)
- Test: `src/test/java/dev/cinder/ui/AnimTest.java` (`approachReachesTargetAndNeverOvershoots`, `zeroDeltaDoesNotMove`), written before `Anim`
- Create: `src/client/java/dev/cinder/ui/CinderMenuScreen.java`, `src/client/java/dev/cinder/input/Keybinds.java`
- Modify: `src/client/java/dev/cinder/CinderClient.java`, `src/main/resources/assets/cinder/lang/en_us.json`

**Interfaces:**
- Consumes: `ModuleManager`, `CinderClient.saveConfig()`.
- Produces: `Keybinds.OPEN_MENU` (a `KeyMapping`, default Right Shift, category `key.categories.cinder`), and `CinderMenuScreen extends Screen` listing every module as a toggle button labeled with `displayName()` and its on/off state.

- [ ] **Step 1: Register `OPEN_MENU` with `KeyBindingHelper` and open the screen from `ClientTickEvents.END_CLIENT_TICK` on `consumeClick()`.** Because it is a `KeyMapping`, it does not fire while a text field has focus.
- [ ] **Step 2: Implement the screen**; clicking a button calls `ModuleManager.toggle(id)` and `saveConfig()`; Escape closes it.
- [ ] **Step 3: Run `./gradlew build`; expect success.**
- [ ] **Step 4: Manual check (needs a display):** `./gradlew runClient`, press Right Shift in a world, toggle a module, restart, confirm the state persisted. If no display is available, say this step is unverified.
- [ ] **Step 5: Commit** `Add menu screen and keybind` and push.

### Task 5: HUD modules (FPS, CPS, keystrokes)

**Files:**
- Create: `src/main/java/dev/cinder/util/CpsTracker.java`
- Create: `src/client/java/dev/cinder/module/hud/FpsCinderModule.java`, `CpsCinderModule.java`, `KeystrokesCinderModule.java`, `HudRenderer.java`
- Test: `src/test/java/dev/cinder/util/CpsTrackerTest.java`

**Interfaces:**
- Produces: `public final class CpsTracker { public CpsTracker(LongSupplier nowMillis); public void click(); public int cps(); }` (counts clicks in the last 1000 ms).
- Consumes: `CinderModule` base; `HudRenderer` registers one `HudRenderCallback` that draws each enabled HUD module at a fixed top-left stack.

- [ ] **Step 1: Write tests** with a fake clock: `noClicksIsZero`, `countsClicksInsideWindow`, `dropsClicksOlderThanOneSecond`, `clickExactlyOneSecondOldIsExcluded`.
- [ ] **Step 2: Run; expect compile failure. Implement `CpsTracker`; run; expect pass.**
- [ ] **Step 3: Implement the three modules and `HudRenderer`.** FPS reads the game's current FPS; keystrokes shows W A S D and both mouse buttons highlighted while held. Register all three in `CinderClient`, disabled by default.
- [ ] **Step 4: `./gradlew build`; expect success. Manual in-client check as in Task 4.**
- [ ] **Step 5: Commit in two pushes:** `Add CPS tracker`, then `Add HUD modules`.

### Task 6: Zoom

**Files:**
- Create: `src/client/java/dev/cinder/module/ZoomCinderModule.java`, `src/client/java/dev/cinder/mixin/GameRendererMixin.java`, `src/main/resources/cinder.mixins.json`
- Modify: `fabric.mod.json` (mixin config), `Keybinds.java`

**Interfaces:**
- Produces: `Keybinds.ZOOM` (default `C`), `ZoomModule.zoomFactor()` returning `1.0` when inactive and `0.25` while the key is held and the module is enabled; the mixin multiplies the FOV returned by `GameRenderer#getFov` by that factor.

- [ ] **Step 1: Write the mixin and module.** Lower mouse sensitivity while zooming by saving the original value on start and restoring it on release or when the module is disabled mid-zoom.
- [ ] **Step 2: `./gradlew build`; expect success.**
- [ ] **Step 3: Manual check:** hold `C` to zoom, release to restore FOV and sensitivity; disable the module while holding `C` and confirm both restore.
- [ ] **Step 4: Commit** `Add zoom module` and push.

### Task 7: Fullbright

**Files:**
- Create: `src/client/java/dev/cinder/module/FullbrightCinderModule.java`

**Interfaces:**
- Consumes: `CinderModule.onEnable`/`onDisable`.

- [ ] **Step 1: On enable, store the current gamma and raise it above the slider maximum; on disable, restore exactly the stored value.** Use an accessor or mixin because the vanilla option clamps its value.
- [ ] **Step 2: Make sure the original gamma is saved only once per enable, and that quitting the game while enabled does not write the raised value into `options.txt`.**
- [ ] **Step 3: `./gradlew build`; manual check that toggling restores the brightness slider value.**
- [ ] **Step 4: Commit** `Add fullbright module` and push.

### Task 8: Low-end mode and frame-cost check

**Files:**
- Create: `src/main/java/dev/cinder/config/Settings.java`, `src/client/java/dev/cinder/ui/FrameTimer.java`
- Modify: `CinderConfig.java` (persist `lowEndMode`), `CinderMenuScreen.java` (toggle), `HudRenderer.java`

**Interfaces:**
- Produces: `Settings.lowEndMode()` (boolean, default `true` so the first launch on weak hardware is safe); when on, `Anim.approach` callers skip animation and snap to target. `FrameTimer` records the nanoseconds spent inside `HudRenderer` and exposes the average over the last 120 frames, shown in the menu footer when a debug toggle is on.

- [ ] **Step 1: Write a test** that `lowEndMode` round-trips through `CinderConfig` and defaults to `true` when absent.
- [ ] **Step 2: Implement; run tests; expect pass.**
- [ ] **Step 3: Manual check on the Surface Pro 1 (requires the device):** read the HUD cost from the menu footer with all modules on; it must be under 0.2 ms. If not, report the number and fix the slowest module before moving on.
- [ ] **Step 4: Commit** `Add low-end mode and HUD frame timer` and push.

### Task 9: CI and release jar

**Files:**
- Create: `.github/workflows/build.yml`

- [ ] **Step 1: Workflow:** on push to `main`, set up Java 21, run `./gradlew build`, upload `build/libs/*.jar` as an artifact.
- [ ] **Step 2: Push; expect a green run on GitHub.**
- [ ] **Step 3: Commit** `Add CI build` and push.

---

## Self-review notes

- Spec coverage: module system, menu (Right Shift), JSON settings, HUD (FPS, CPS, keystrokes), zoom, fullbright, 1.21.4 and Java 21 are all covered. Launcher work is out of scope for this plan.
- Not verifiable in this environment: anything that needs a running game window (Tasks 4 to 7 manual checks). Those are marked as manual and must be run on a machine with a display.
