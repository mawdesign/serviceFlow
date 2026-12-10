# ArtCraft core refactor: factual review

Review date: 2026-12-07. Read-only; nothing was built or run from the cloned code. Impact on consuming projects is not assessed.

## 0. Revisions reviewed

| Repo (storytold/) | HEAD sha | Branch |
|---|---|---|
| craft-libs | d5b76fe088d6ff9ee229a07bb7c41f4dcb583697 | main |
| deckcraft | d87969e9a684b614055d478f090955eb4ebe17ef | main |
| wordcraft | 3abcdfe227f6afbd830caeacc8a5ce9f4f003be4 | main |
| vectorcraft | 3a7aa0b415515bdb90b874e6476ad9ec40364e59 | main |
| egui (fork) | 9b9b66208b8c6bf2293ff7f0b0f8fe0352c7690d | default (10 commits past craft-libs' pin) |
| winit (fork) | 7f66c996e6a565a8dfd47c452480bc40294c81b7 | default (not the pinned line) |
| autocraft | 0396e725dc22a414f9feb731ed8fd731e7a08ffd | main |
| craft-common-actions | fbffb606de3d4809dea44ae6a855c4a65288a533 | main |
| craft-contrib | 30fa85fb30256b43ab11dac950fc28df0c342f94 | main |
| craft-i18n | ccb39515026d37268e0bfe5aaffefebdb73fbb25 | main |
| craft-anything | bb3209f684b1c46c7bb03a7786a9bef06c02738a | main |
| tokencraft | 40daa67ecd876e2e3bf8d1e3383049cc43116e6b | main |

Baseline: craft-libs `14d5dbb50c317b8747a9cf9eb35ab8a22515f137` (2026-11-01), egui `6d518fc799681571963842f95b55a6b68431b15a`, winit `a517b3846ee8457d84ee4975110bfda6797c44dc`, egui/eframe 0.37.0, wgpu 30.0.1 (crates.io). The upstream clones used were temporary and are not kept.

## 1. Summary: what, when, why

**Scale since baseline:** baseline is an ancestor of HEAD; 15,611 commits (2,344 first-parent), 9,889 files, +2.56M / -114k lines; `crates/` went from 28 to 256 directories. Much of the growth is file formats and codecs moved out of apps into craft-libs.

**The refactor is the "Craft framework"**, a shared UI/design-system layer:
- Built on a branch `next` (commits from 2026-11-11, e.g. `e59460135`, `a2676b8ea`, `e4d2fc38f`).
- Merged by craft-libs PR #3536 "Merge next into main" (2026-11-25, merge `90e14375a`; +842,743 / -168,572, 5,909 files), then #3644 (2026-11-27, `385578b17`, second round). #3645 retired `next`.
- DeckCraft framework changes: craft-libs #4278 (2026-11-30). MaterialCraft: #4301 (2026-12-03).
- Work after that continues on `main` (windowless root, transparent popups, egui repins on 2026-12-06).

**Why** (`craft-libs/docs/craft-framework.md`):
> "The Craft framework is the shared layer under every Craft app, supplied by `craft-libs` as one library. ... The framework builds each feature once and uses it everywhere, so copies cannot drift apart in look, behaviour, accessibility and translation." (1.1)

> "Everything is built in `craft-libs` first ... A gap is library work. ... No app workaround." (9.1)

**Core changes**
1. `craft-ui` is now a re-export facade over six crates (`craft-ui-contract`, `-widgets`, `-panels`, `-canvas`, `-patterns`, `-shell`). Old code in it was largely replaced (126 files, -43.8k lines in `crates/ui`).
2. A `craft` facade crate: "An app has one dependency, one pin and one import root."
3. A per-window **runtime** that apps install on the egui context and hook each frame; it takes over parts of input handling.
4. A **host convention** (`craft-host`): "services in, edits out".
5. A token/theme system (`craft-theme`) with a design lint.
6. **No compatibility shims** (9.8): "No old path is kept as a `#[deprecated]` alias or shim: an app's pin bump past layer 5 needs the app's code moved to the new paths in the same change." Old-to-new mapping is in `migration/api-map/*.toml`; the porting guide is `docs/porting.md`.

**Stale docs to be aware of:** parts of `craft-framework.md` (3.7, 9.3-9.9) and `porting.md` still describe `next` as live and quote old egui revs. `README.md` "Use a released version" advertises tag `v0.1.0` (dated 2026-10-12, five crates, egui 0.36), but `git ls-remote --tags` and the releases API returned nothing for craft-libs. Note that `AGENTS.md` now says breaking changes should be additive/deprecated where several apps would break; the framework merge itself did not do that.

**Status per the design doc:** steps 0-5 done; 6a done, 6b "built, fix pass pending"; step 7 built; GPU canvas "next"; step 8 (office-style shell, audio, code editor, **slideshow presenter**) "planned". The table may lag the code.

## 2. Our nine crates (plus craft-fonts-build)

None of them was renamed or removed. All remain `version 0.1.0`, edition 2024, `rust-version = 1.95`, licence `MIT OR Apache-2.0`. "New deps" lists notable direct additions in `Cargo.toml`.

Method: signatures were compared by a line-based scan of `pub` items at both revs plus a field/variant diff, then spot-checked. It is not a compiler-level API diff (no cargo-semver-checks). Trait impls, auto-traits and behaviour changes are not covered.

| Crate | Structure | Public API breaks | New dependencies / features |
|---|---|---|---|
| craft-ui | **Split** into six crates; `craft-ui` is the facade | Near-total, see 2.1 | craft-ui-{contract,widgets,panels,canvas,patterns,shell}, craft-cloud-ui (non-optional). Via contract: behavior, theme, host, keymap, window, quit, platform, settings, i18n, tracked, codepage, svg; accesskit 0.25, inventory, siphasher, web-time, toml 1.1 |
| craft-window | Same crate, much larger (+5.1k/-1.2k) | Yes, see 2.2 | craft-atomic, -behavior, -host, -settings, serde, serde_json; Linux x11rb; macOS muda, craft-appkit; Windows winsafe, craft-win32. **Feature `egui` renamed `ui`**; new `appkit` |
| craft-text | Same crate; gained egui UI, find, spell, composer, lists, quotes, styles | **Feature `linebreak` removed** (module now always built; not in `default` list). `hyphen::dict::Dictionary::to_bytes` gone from public surface. `linebreak` and `segment` core signatures otherwise unchanged; `Method::KnuthPlass { pass }` only reformatted/documented; a shared work limit now falls back to greedy | serde (non-optional); optional kurbo, regex, craft-ui stack. New features `ui`, `find`, `spell`, `positioned`, `font-picker`, `screen-testing`, `suite` |
| craft-font-catalog | Same; gained shaping, outlines, generic families, change watching | Additive in the main. `FaceInfo` gained public fields (`outlines`, `weight_class`, `family_class`, `panose`, `fixed_pitch`, `file_bytes`), which breaks struct literals/exhaustive destructuring | **harfrust 0.13**, **skrifa 0.47**, kurbo, unicode-bidi, unicode-segmentation; Windows craft-font-os-windows (a crate that uses `unsafe`) |
| craft-atomic | Same | None found. Additive: `atomic_write_checked`, `write_new_checked`, `sweep_temp_files`, `read_only_location`, `written_but_not_flushed`, `NotFlushed`. `WriteOptions` has a new pub field `copy_when_refused` | rustix 1.1.6 on more targets |
| craft-settings | Same; adds browser storage, profiles, presets, `Remembered<T>`, `SharedSettings` | See 2.3 | craft-host, log, serde_json, web-time; wasm web-sys (localStorage) |
| craft-dialogs | Same; adds `save` (SaveFlow), `service` (FileService), `ui` | See 2.4 | craft-atomic, -host, -i18n, -platform (zbus etc.); optional craft-ui, -browse, -behavior |
| craft-keymap | Same crate; **egui dispatcher and shortcuts dialog removed** | Yes, see 2.5 | craft-host, craft-i18n (now mandatory), craft-tracked, craft-ui-macros, craft-xml; optional global-hotkey. **Features `ui`, `snapshot` removed**; `global` added |
| craft-i18n | Same; adds dates, relative age, message matching, bidi isolation, word sets | None found (existing `Embedded`, `I18n::new` unchanged; `number` re-export widened) | icu_calendar, icu_datetime, icu_time, chrono; build-dep brotli; wasm brotli-decompressor |
| craft-fonts-build (also pinned by us) | Same | `EmbeddedFace` gained pub field `role: Option<&'static str>` (new `const fn new` constructor). `Error`: `NotTrueType` removed; `OutsideCheckout`, `LineBreakInPath`, `HashMismatch` added | `subset` now uses craft-font-subset (HarfBuzz FFI is outside the workspace) instead of skera/skrifa |

### 2.1 craft-ui

`docs/craft-framework.md` 9.8: modules `capture`, `combo`, `direction`, `icons`, `ime`, `localized`, `panes`, `printing`, `theme` are **gone**; `buttons`, `docking`, `fonts`, `layout`, `tabs`, `testing`, `text` keep their names but hold new types.

Features: old `serde`, `native-windows`, `screen-testing` removed; now `app`, `testing`, `snapshot`, `suite`, `color_fonts`, `system_fonts`, `share`, `cloud`, `esign`.

| Old | New |
|---|---|
| `docking::surface::DockArea::new(id).show_content(ui, &layout, &style, &mut content) -> DockOutput` (app applies actions) | `craft_ui::patterns::dock::DockArea::new(label, Bind<Workspace<P>>, &mut dyn DockPanels<P>, DockConfig).show(ui) -> DockAreaOutput<P>`; the area applies actions to a bound workspace itself. `DockArea::read_only(label, &Layout<P>, ..)` for display |
| `trait DockContent<P> { body, logical_label, permissions, limits, icon, .. }` | `trait DockPanels<P> { spec(&P) -> PanelSpec; body; group_view; group_header; panel_rows; .. }` |
| `docking::model::{Layout, Node, Action, Permissions}`, `docking::Workspace`, `layout::SplitSize` | `craft_behavior::dock::*`. `SplitAxis::{Horizontal, Vertical}` renamed `X`, `Y` (serde aliases load old saves) |
| `docking::surface::{DockStyle, DockOutput}` | `docking::DockRootStyle` + `DockConfig`; `DockAreaOutput` |
| `docking::PanelLimits` | `contract::SizeLimits` |
| `theme::WidgetPalette::apply_to(..)` | Module removed; styling comes from `craft-theme` tokens via `craft_ui::style` |
| `combo::ComboBox` | `pickers::ComboBox::new(label, Bind<String>, &[Entry<String>])` or `Select` |
| `panes::PaneHost` | `patterns::dock::PaneArea` |
| `fonts::{UiFonts, Stack, Family, I18nScripts, ..}` | Same paths (api-map `status = "same"`); `UiFonts::new(&dyn LanguageScripts)`, `.app_face`, `.craft_faces`, `.served_faces`, `.ui_language`, `.install(ctx) -> Stack` present |

**Runtime requirement** (`craft-framework.md` 2.2). An app either implements `ShellApp` and calls `shell::app::run(AppSpec, ..)` (facade feature `ui-app`), or keeps its own `eframe::App` and calls:
- `craft_ui::shell::embed::install(ctx, InstallSpec, &UiFonts) -> Result<Stack, InstallError>` once
- `embed::before_input` in `raw_input_hook`
- `embed::logic` in `logic` (owns the root close path)
- `embed::before_ui` in `ui`

`install` takes over, for the whole window including the app's own egui widgets: Tab order, F6/Shift+F6, Escape routing, F10/Alt menus, edit and clipboard chords while framework editors are focused, IME, key releases, focus surrender, keyboard zoom (egui's is turned off), Quit (Cmd/Ctrl+Q), close requests, wheel scaling, and one press per pass. Details and opt-outs are in the 2.2 table. Framework dialogs run on a `DialogHost`.

### 2.2 craft-window

| Old | New |
|---|---|
| feature `egui` | feature `ui` |
| `craft_window::decorate(builder, &Frame)` | `craft_window::policy::apply(builder, &Frame)` |
| `title_bar::{empty_area, sync_movable, window_movable, action, DoubleClick, ..}` | module removed; `mac::set_movable(movable, &mut applied)`, `desktop::double_click()`; empty area is the framework header's move band |
| `Viewports::show(ui, &mut WindowList<T>, builder, content) -> Vec<WindowEvent>`, `WindowEvent`, `child_viewport_id` | **removed**; use `craft_ui::shell::DocumentWindow` / `ViewportWindow` |
| `place::{Rect, cascade, CASCADE_STEP}`, `WindowList::{outer_rect, set_outer_rect, cascade_origin}` | removed from the public surface; placement is in `restore::Store` |
| `policy::Os::Web` | `craft_host::target::Os` re-export; browser is `Runtime::Web` |

Still present: `Prefix`, `Choice::probe(prefix)`, `Choice::frame()`, `WindowList`, `WindowMenu`. New: `restore` (window placement persistence), `system::{WindowSystem, FakeSystem, ListingWindows}` (monitor listing), `native_menu`, `capture::MonitorArea`.

**Monitors:** `craft_ui::shell::embed::listed_monitors(cc) -> Arc<dyn WindowSystem>` (feature `app`) now lists monitors, refreshed each second; the doc says it "lists none on macOS while the displays have different scales". Fork APIs `ViewportBuilder::with_monitor(index)` and `ViewportCommand::SetMonitor(index)` still exist at the new egui pin.

**New app mode:** windowless logical root (`RootViewportMode::Windowless`, egui fork PR #91) for one-window-per-document apps. Linux X11/XWayland, some Glow/Wayland setups, Android and iOS return `UnsupportedConfiguration`. WordCraft records a fallback in `docs/adr/0001-hidden-root-window.md`, and notes that dialogs cannot yet be parented to a document window there.

### 2.3 craft-settings

- `trait Settings` adds defaulted items `const FOLDER_NAME = APP_ID` and `fn merge_rule(path: &[&str]) -> MergeRule`. Existing impls keep compiling unless names collide.
- `SettingsStore::{open, open_with, get, update, tick, flush}` unchanged in name/shape.
- `migrate::import_legacy<T>(files: &[LegacyFile<T>]) -> Option<(T, PathBuf)>` becomes `import_legacy<T>(files: &dyn SettingsFiles, legacy: &[LegacyFile<T>], errors: &mut Vec<SectionError>) -> Option<Imported<T>>`.
- `LegacyFile<T> { path: PathBuf, parse: fn(&[u8]) -> Result<T, String> }` becomes `{ paths: Vec<PathBuf>, parse: ParseLegacy<T> }`.
- `OpenOptions` gains `files: Arc<dyn SettingsFiles>`; `LoadReport` gains `warning`, `damaged`; `Resolved` gains `warning`.
- Browser persistence now exists (`LocalStorageFiles` / `BrowserFiles`); at baseline wasm had no store.

### 2.4 craft-dialogs

- `pub type Wake = Arc<dyn Fn() + Send + Sync>` becomes `pub use craft_host::Wake` (invoked as `wake.wake()`); constructor call sites using a closure need checking against the new type.
- `Answer` gains variant `Saved { path, filter }`, returned by a Save with two or more file types on the crate's own sheet: exhaustive matches break.
- `FileDialog` gains pub field `format_label`.
- The custom show override closure now returns `native::Shown` (was `()`), which affects test fakes using it.
- wasm: the facade marks `dialogs` "native only"; README still lists wasm as a follow-up. `native.rs` changed substantially; whether it now compiles for wasm was not checked.

### 2.5 craft-keymap

| Old | New |
|---|---|
| `egui::Dispatcher` (`new`, `with_repeat`, `with_layout`, `dispatch(&mut InputState, &Keymap, &Active) -> Vec<Hit>`, `dispatch_filtered`) and `egui::Hit` | **removed from craft-keymap**. Left: `egui::{platform(ctx), matches(&Chord, ..)}`, `KeyInput::from_egui`, `Keymap::lookup(&Chord, double, &Active) -> Lookup` (signature unchanged), new `lookup_where`, `lookup_nested`, `hold_of`. In framework apps the runtime dispatches and reports fired commands in `FrameOutput` |
| `Bindable`, `Kind` | `CommandDef`, `CommandKind`; `Keymap::new(Vec<CommandDef>, Scopes, Platform)` |
| `enum Platform { Mac, Windows, Linux }` | `pub use craft_host::target::Os as Platform` (now `#[non_exhaustive]`) |
| `Trigger { double: bool }` | `Trigger { press: PressKind }`, adds hold bindings |
| `ui::{ShortcutsDialog, DialogState, ..}` (feature `ui`) | moved to `craft_menu::shortcuts::*` |
| `ImportOptions::remembered: BTreeMap<String, CommandRef>` | `BTreeMap<String, Option<CommandRef>>` |

`AssignError`, `Problem` and import reports gained variants/fields. `Overrides` remains.

## 3. New shared crates a presentation app might use

From `craft-framework.md` 3.4 and the `craft` facade features. Listed for relevance only; not evaluated.

| Area | Crates |
|---|---|
| Framework | `craft` (facade), `craft-host`, `craft-theme`, `craft-theme-store`, `craft-behavior`, `craft-tracked`, `craft-menu` (menus, ribbon, keytips, shortcuts dialog) |
| Documents/pages | `craft-pages` (thumbnails, page views; `show` and `ui::show` presenter are **planned**, step 8), `craft-review`, `craft-table`, `craft-timeline`, `craft-draw`, `craft-layers`, `craft-color-ui`, `craft-font-manager`, `craft-font-store`, `craft-browse` |
| Presentation formats | `craft-pptx`, `craft-drawingml`, `craft-opc`, `craft-cfb`, `craft-ppt-binary`, `craft-odf`, `craft-deckcraft-format`, `craft-xml`, `craft-zip`, `craft-rtf`, `craft-pdf` |
| Media | `craft-media`, `craft-audio`, `craft-video`, `craft-image-codecs`, `craft-svg`, `craft-metafile` |
| Platform/services | `craft-platform` (clipboard, file watch via `notify`, appearance), `craft-quit`, `craft-update`, `craft-nightly`, `craft-automation`, `craft-mcp-server`, `craft-web-host`, `craft-web-api`, `craft-gpu-*` |
| Build/test | `craft-i18n-build`, `craft-ui-test-kit`, `craft-testkit`, `craft-design-lint` |

## 4. Forks, patches and how to depend on core

### Forks
| | Baseline | craft-libs HEAD |
|---|---|---|
| storytold/egui | `6d518fc7...` | `6efc317490d9aaac118cd7a2bc9471b0a2eca96d` (fast-forward, 132 commits; still 0.37.0) |
| storytold/winit | `a517b384...` | `3fd7ae64762f82a73b78bd24f453f82c4291067d` (fast-forward; still 0.30.13) |
| wgpu | 30.x crates.io | unchanged. `storytold/wgpu` exists but neither craft-libs nor the checked apps patch it |
| MSRV/edition | 1.95 / 2024 | unchanged |

egui additions the framework needs include pass-record capture/replay, focus and IME controls, layer ordering, popup behaviour, `Event::SystemTheme`, OpenType features, per-window AccessKit adapters, windowless root, per-window transparency, lost-device handling (`PATCHES.md` in the fork). winit additions include Windows tool windows (`with_tool_window`, required by egui-winit at this pin), Wayland activation token and pinch, Alt codes, lost frame callback.

`craft-framework.md` 3.7: "An app must also patch egui and winit to the same forks, because `[patch]` applies only at the workspace root. An app that moves its egui pin without moving its winit pin fails to compile on Windows." `craft::egui_fork::{GIT, REV, WINIT_GIT, WINIT_REV, check_lockfile(&str)}` lets an app's xtask verify its `Cargo.lock`.

Caution in the same doc: a runtime note says a direct `wgpu::Device::set_device_lost_callback` call replaces egui's callback; apps should use `RenderState::set_device_lost_callback` (CHANGELOG "egui window surfaces").

### `[patch.crates-io]` entries
For egui: `ecolor, emath, epaint, epaint_default_fonts, egui, egui-winit, egui-wgpu, egui_glow, egui_kittest, eframe` at the egui rev, plus `winit` at the winit rev. Add `egui_extras`, `egui_system_font_provider`, `egui_demo_lib`, `egui_inspection` if used (DeckCraft lists them).

craft-libs' own manifest also patches vendored `krilla, hayro*, linesweeper, vello_common, vello_cpu (0.0.8), skrifa (0.44.0), kurbo (0.13.1)`. These do not propagate. DeckCraft copies only `krilla` (for craft-pdf `write`); VectorCraft/WordCraft copy hayro (WordCraft also krilla, linesweeper). In the nine crates' graph, `craft-pdf` comes in through craft-ui-patterns with `default-features = false` (default is empty), so krilla/hayro appear not to be needed. The skrifa vendor patch fixes a hinter hang on Hebrew in unhinted faces (commit `37d0532f4`) and kurbo patches fix stroker bugs; a consumer without those patches gets the crates.io versions.

Other: craft-libs sets `[profile.dev.package.symphonia-bundle-flac] overflow-checks = false` for apps decoding 32-bit FLAC.

### Transitive graph for our crates (from manifests, all targets unioned)
`craft-ui` alone brings 31 workspace crates; the nine plus fonts-build together bring 34: appkit, atomic, behavior, cloud-ui, codepage, dialogs, docpath, font-catalog, font-os-windows, fonts-build, geom, host, i18n, keymap, pathops, pdf, platform, quit, settings, svg, text, theme, tracked, ui, ui-canvas, ui-contract, ui-macros, ui-panels, ui-patterns, ui-shell, ui-widgets, win32, window, xml. `craft-text` without `ui`, `craft-atomic`, `craft-i18n` stand alone. Version points: `skrifa` appears at both 0.44 and 0.47, `harfrust` 0.13, `toml` 1.1, `quick-xml` 0.41, `resvg/usvg =0.48.1`.

### How consumers reference core
- **Git `rev`**, one rev for all craft-libs crates. No submodules, path deps or crates.io publishing. Shared standard (rule 10): "Git dependencies SHOULD come only from storytold, with all storytold/craft-libs crates at one `rev` that is merged on storytold/craft-libs `main`; a `rev` move is its own PR."
- Apps mostly add `version = "0.1.0"` or `"=0.1.0"` beside `rev`.
- The framework doc recommends the single `craft` facade with features; DeckCraft and WordCraft use it, alongside some direct `craft-*` entries (including `craft-ui`, `craft-i18n`, `craft-fonts-build`).
- Tags: see section 1; none exist.
- Optional data repos as build inputs, not Cargo deps: `craft-fonts` (`CRAFT_FONTS_DIR`), `craft-i18n` catalogs (`CRAFT_I18N_DIR`, pinned in a `craft-i18n.rev` file). The data repo is `storytold/craft-i18n`; the crate README still links `benandez/craft-i18n`.

| App | craft-libs pin | Date / behind HEAD | egui | winit |
|---|---|---|---|---|
| deckcraft | `82ae5969` | 11-30 / 3,071 | `07c20531` | `0dfcec0e` |
| wordcraft | `476e89ca` | 12-06 / 299 | `399fc6e0` | `3fd7ae64` |
| vectorcraft | `9b39bc4c` | 12-06 / 68 | `6efc3174` | `3fd7ae64` |

Pins move frequently and each app takes the matching fork revs.

## 5. Architecture, philosophy, guidelines

### 5.1 craft-libs layering (`docs/craft-framework.md` 3.1)
Tier 0 engines/services (no egui; egui conversions behind a feature) -> Tier 1 UI library -> Tier 2 families -> Tier 3 `craft` facade. "A crate depends only on lower tiers." "The UI library names no document concept and never depends on a family." "A family keeps core types at the crate root and egui UI in `ui` behind the `ui` feature." "No family's `ui` depends on another family's `ui`, except on `craft-color-ui`."

Enforcement: `crates/craft/tests` (features table, family dependency rule, fork check); `craft-design-lint` (`check`, `check-clippy`, `structure`; `design-lint.toml`, `design/layers`, `design/exceptions`; rules `literal-size/*`, `raw-colour/const`, `style-mutation`, `tooltip/stock`, `clippy/inner-allow`; marker `// design: allow(reason)`).

Principles (1.3): "Apps ask for meaning. A raised surface, a primary button, muted text. Never a colour or pixel size." "Apps own the document. Features hold no document state or undo history." "Accessibility and translation are required." "Behaviour follows the industry original."

State flow (3.5): app installs a `Host` (identity, i18n, settings, commands, files, jobs); features read `Host::of(ui)`; apps implement small model traits; features return `EditEvent::{Begin, Update, Commit, Cancel, Set}` which the app applies to its own undo stack; background work goes through host `Jobs`/`JobQueue`, "never on a thread a feature starts". Rendering (3.6): pass-aware runtime with `MemoView`, `Lazy`, layout memory.

### 5.2 Apps: DeckCraft (and WordCraft)
**Workspace:** `crates/*`, `apps/*`, `xtask`; edition 2024, resolver 3, rust 1.95, `unsafe_code = "forbid"`; clippy `cognitive_complexity`, `too_many_arguments`, `wildcard_imports` = deny; no `rust-toolchain.toml`.

**DeckCraft layers** (`AGENTS.md`, `xtask/src/layers.rs`, `docs/architecture.md`): L0 geom, color; L1 model, fonts; L2 text, media, anim, format; L3 render, pptx, ppt; L4 pdf; L5 engine; L6 ui-egui, mcp; apps exempt. `cargo xtask layers` enforces downward-only dependencies and no egui/eframe/winit/egui_kittest/rfd/bevy* below L6. The mechanism is the same as in our earlier notes. The list does not name `craft*` crates.

**WordCraft:** geom; doc, fonts; layout, docx, docbin, formats; render, pdf; engine; mcp, zotero; ui-egui; `xtask layers` bans UI crates below ui-egui. Has `GLOSSARY.md`, `docs/adr/`, `docs/specs/`.

**Command/state:** unchanged core in DeckCraft: `CommandSpec { id, label, menu, shortcut, params, enabled, run, journal, undoable }`, `Session::execute(id, &Value)` inside a panic guard, shared by UI, CLI, JSON control channel and MCP. Standard rule 14: "Panels SHOULD change engine state only through registered commands ... Every feature SHOULD also work without the GUI, through the automation interface." Rule 18: MCP entry points "MUST refuse to start without `--automation-read-root` and `--automation-write-root`".

**UI port (DeckCraft):** two stages. PR deckcraft#2346 (2026-11-26) "minimal port": own egui UI hosted through the embed hooks, listing known behaviour differences (Tab/F6, key ordering, IME, macOS Cmd+Q not asking about unsaved work). Then the full port, merged via #2449 (`7c5bbeda`, 2026-11-30): UI now uses `craft::ui::{runtime, contract, buttons, dialog, patterns, ..}`, `craft::host`, `craft::menu::ribbon`, `craft::automation`, `craft::text::ui`, and framework `WindowHost` for show and presenter windows. DeckCraft still has its own `text`, `fonts` and `render` crates (skrifa 0.47, harfrust 0.13, vello_cpu 0.2).

### 5.3 Testing
Rules (`craft-contrib/standards/testing.md`, RFC-0071; summarised in each AGENTS.md):
> "A test SHOULD stay only if you can write all three of these: Invariant... Breaking change... Only this test..." and "the burden is on keeping a test, not on cutting it."

> "Tests SHOULD assert relations ("inside", "wider than", "changed"). They SHOULD NOT assert exact values we chose or timings." (rule 28)

Rule 30: one integration binary per crate, `tests/it/main.rs` (apps do not yet fully conform). Rule 31: no deleting/ignoring tests to pass. Framework: shared component suite, per-component stories, text token dumps as theme regression gate, `craft-ui-gallery`, `cl render` PNGs ("no test compares pictures"), feature split `testing` (apps) vs `suite` (framework). App port acceptance uses old/new screenshot comparison through `craft-automation`. The egui fork's `egui_kittest` harness runs `raw_input_hook`, so tests must install the runtime.

### 5.4 CI
- Apps call `storytold/craft-common-actions/.github/workflows/gate.yml@main` (default command `cargo xtask ci`, Ubuntu 24.04, cargo-nextest 0.9.150, wasm target; optional test sharding, nextest archives, changed-crate selection).
- DeckCraft `xtask ci`: fmt, pdf-deps, clippy `-D warnings`, test, doctest, assets, layers, wasm. macOS is built only by the release workflow (`docs/architecture.md`).
- Also: house-rules, lockfile, nightly (signing/dispatch), freebsd, windows-arm64, nix, packaging-lint, sonarcloud, `actions.lock`; step-security harden-runner; CodeRabbit.
- craft-libs `workspace.yml`: native on selected platforms, Rust 1.95 MSRV job, wasm check of `craft-ui` and `craft-settings` (all features). Local entry point is `tools/cl` with a `feature-root` crate to unify features (`docs/development.md`: "a cargo workspace of 157 crates"; HEAD has 256 crate directories).

### 5.5 Agent and coding guidelines
Every repo's `AGENTS.md` now begins with a generated copy of `craft-contrib/standards/app-agents.md` (RFC-0072, 2026-11-19/20), followed by "## This repository"; `CLAUDE.md` is `@AGENTS.md`. Changes go through RFCs (RFC-0000). Notable rules besides those quoted: Rust-only apps (11); no silencing lints, no panics in non-test code (13); no partial behaviour presented as success (15); English-as-key i18n (16); accessibility including keyboard, roles, 4.5:1/3:1 contrast (21); clean room, "MUST NOT read GPL, LGPL or AGPL source" (23); reusable code belongs in craft-libs and "An app SHOULD NOT depend on another app's crates" (9). craft-libs adds: "Write APIs that can change without breaking consumers ... prefer additive changes".

Rustfmt is still `max_width = 150`, `use_small_heuristics = "Max"`. DeckCraft's `clippy.toml` now only has test allowances and `cognitive-complexity-threshold = 30` (the earlier `egui::ComboBox` ban noted in our DeckCraft notes is gone).

### 5.6 Related repos
| Repo | Part of the refactor? |
|---|---|
| craft-common-actions | Yes for CI: shared workflows/actions |
| craft-contrib | Yes for process: standards and RFCs. No code |
| craft-i18n | Translation and language data; build input, not a code dependency |
| autocraft | No library role. A TypeScript model harness that triages and merges issues/PRs across the org; explains the volume of automated changes and `autocraft_regression_*` test files |
| craft-anything | Separate app/tool; some crates in craft-libs came from it (e.g. craft-elf). Not needed |
| tokencraft | Unrelated: AI provider gateway, AGPL-3.0 |
| craft-ai-integrations | craft-libs depends on it for `craft-ai-agents` (optional agent features) |

## 6. Licences
- craft-libs: `LICENSE-MIT`/`LICENSE-APACHE` unchanged; workspace `MIT OR Apache-2.0`. One crate overrides it: `craft-http-url` is `Apache-2.0` only. GitHub's repo badge shows "apache-2.0" but the dual files remain.
- `NOTICE`/`ATTRIBUTION.md`/`licenses/` grew: vendored hayro/krilla and others, Fogra data, language data, icon sets, `acadrust` (**MPL-2.0**, via optional `craft-dwg`), jpeg-encoder, prc-rs.
- `craft-text`: new Slovak hyphenation is behind `slovak-gpl` (**GPL-2.0+** data), excluded from `all-languages`; its manifest warns that any dependency enabling `hypher/slovak` (hypher's defaults) embeds it through feature unification.
- Shared allowlist: `craft-contrib/standards/licences.md` (permissive, CC-BY(-SA), OFL; MPL-2.0 only for unmodified dependencies).
- ArtCraft name/logos are trademark-licensed (`docs/brand/LICENSE-brand.txt`).
- craft-i18n has some language data under non-allowlisted `LicenseRef-*` pending an RFC.
- DeckCraft, WordCraft, VectorCraft: `MIT OR Apache-2.0`. TokenCraft: AGPL-3.0.

## 7. Not verified
- Nothing was compiled, tested or run: not whether the nine crates build together natively or for wasm32 at HEAD, with which patches, how long, or how large.
- Whether `craft-dialogs` or `craft-window` (feature `ui`) compile for wasm32; CI's wasm job names only craft-ui and craft-settings in what I checked (other workflows such as `wasm-checks.yml` were not read in detail).
- The API comparison is textual; it can miss changed fields on items behind cfgs, trait method changes, and behaviour changes, and may count moved-and-re-exported items as removed.
- Behaviour of framework components in an app that does not call `embed::install`, and behaviour of the runtime's input takeover with a multi-viewport fullscreen output.
- Whether persisted data (settings files, saved dock layouts, keymap overrides) from the baseline loads unchanged, beyond the documented serde aliases for split axes.
- Actual lockfile resolution (duplicate versions of skrifa/kurbo etc.) for a consumer.
- Status of framework steps versus code; the design doc is partly stale.
- Why the `v0.1.0` tag/release is absent.
- VectorCraft was examined only for pins and workspace metadata; WordCraft was the second app studied.
- craft-anything, tokencraft, autocraft were skimmed (README/licence level).
