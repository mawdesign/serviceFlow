# ArtCraft craft-libs refactor: impact on serviceFlow

Date: 2026-12-07. Subject: serviceFlow `phase-1` @ `7ccf863` against craft-libs `main` @ `d5b76fe` (egui fork `6efc3174`, winit fork `3fd7ae64`). Inputs: `artcraft-refactor-review.md`, the cloned sources, our manifests, ADRs, `xtask/src/layers.rs`, TODO.md, `.sf-notes/conventions.md` and `craft-libs.md`, plus a trial upgrade in a throwaway clone (temporary, not kept).

## 1. Recommendation

**Do not adopt the Craft framework. Do not bump the pin now. Bump later, as one small standalone ticket, and only the egui-free and service crates.**

1. **Now (Phase 1 close-out):** stay on `14d5dbb`. The hardware tests in TODO.md (output window, second monitor, clicker, Windows 11, Mac) and the #27 speed work should run against the stack they will ship on. Bumping changes the egui and winit forks under exactly the code those tests cover (132 egui commits, including focus, popup, pointer-press and input changes), which would void any test done before the bump.
2. **After hardware testing, before Phase 2:** move the pin in one ticket that stays off the framework:
   - drop `craft-ui` (we use only its dock, for three fixed panels) and replace it with plain egui panels;
   - keep our own key dispatch, built on craft-keymap's surviving core (`Matcher`, `KeyInput::from_egui`);
   - replace the Keyboard Shortcuts dialog. The old one was removed. Its successor (`craft_menu::shortcuts`) is a framework component that needs the runtime and an installed `Host`.
   The trial did this in about 75 changed lines. It compiles natively and for wasm32, and 687 of 688 tests pass. The one failure is the dialog test, because the dialog was stubbed.
3. **Never install the runtime** (`embed::install`) while the Escape-unbound rule and the clicker keys matter. The runtime takes over Tab, Escape, the arrows when nothing has focus, Cmd/Ctrl+Q, the close path and key pacing for the whole window (section 4). That would make our two most safety-critical behaviours depend on upstream's routing. Upstream follows PowerPoint, where Escape ends the show.
4. **Re-word ADR-0006** (section 6). The ADR says we "build the UI on craft-libs". That premise has changed: craft-libs is now a framework with a "no app workaround, no shims" policy. Our relationship should be "we use selected craft-libs crates as libraries; we do not host the framework".

Why not adopt: the benefit is a design system, theming, accessibility plumbing and future families. For a single-purpose operator app that is feature complete, it does not pay for:
- rewriting the shell;
- risk to clicker and Escape behaviour;
- a much larger dependency graph (447 to about 611 lock entries; section 3.3);
- tracking an upstream that moves its pin several times a week and promises no compatibility (craft-framework.md 9.8; no `v0.1.0` tag exists).

DeckCraft's own port shows the friction. It works around the runtime for Tab on its slide (`deckcraft/crates/ui-egui/src/app/keys.rs`, "#78"), and its minimal port listed known behaviour differences, including Cmd+Q not asking about unsaved work.

## 2. Our actual use of craft-libs (call sites)

| Crate | Where we call it | What for |
|---|---|---|
| craft-ui | `app/src/lib.rs:26-27` (imports), `:53` (`dock: Layout<Panel>`), `:75-90` (`default_dock`), `:103-125` (`impl DockContent`), `:284-298` (`DockStyle::from_ui`, `DockArea::show_content`, `apply_all`) | Fixed 3-panel layout (Set/Library left, Slides centre), not persisted |
| craft-keymap | `app/src/shortcuts.rs:14-15,44-77,97-161` (`Bindable`, `Keymap`, `egui::Dispatcher`, `Active`, `Policy::Steal`, `egui::platform`); `app/src/lib.rs:57,248,321-347` (`ui::{DialogState, ShortcutsDialog, I18nText, Outcome}`); `app/src/prefs.rs:14-15` (`Overrides`, `overrides_list`); `app/tests/shortcuts.rs:8` | Clicker and operator shortcuts, rebinding dialog, persisted overrides |
| craft-window | `app/src/lib.rs:645-648` (`Choice::probe`, `Prefix`, `decorate`) | Control window decorations only |
| craft-dialogs | `app/src/data_root.rs:13,55,97,163-171,201`; `app/tests/data_root.rs:7` | Data-root folder picker (native) |
| craft-settings | `app/src/data_root.rs:14,53`, `app/src/prefs.rs:33-37`, `app/src/main.rs:17`, `app/tests/data_root.rs:8` | `config.toml` prefs (native) |
| craft-font-catalog | `app/src/fonts.rs:49-63` (`Catalog::global`, `scan_in_background`, `resolve`, `load`) | System fonts for the renderer (native) |
| craft-i18n | `app/src/i18n.rs:7-22` | `tl!` lookups, `fmt` |
| craft-text | `crates/render/src/layout.rs:10-12` (`bidi`, `linebreak`, `segment`) | Slide line breaking |
| craft-atomic | `crates/storage-fs/src/lib.rs:137-147` (`atomic_write`, `write_new`); `*.craft_tmp` in `crates/storage-fs/tests/contract.rs:136,208` | Crash-safe writes |
| craft-fonts-build | **no call site.** It is pinned in `Cargo.toml:37` but no crate depends on it | Can be removed from `[workspace.dependencies]` |

egui and winit use that the forks could affect:
- `app/src/native.rs`: winit `ApplicationHandler` wrapper around `eframe::create_native` (monitor enumeration).
- `app/src/output.rs:198-199`: `show_viewport_immediate`, `close_requested`.
- `app/src/lib.rs:364`: fork-only `ViewportCommand::SetMonitor`.
- `app/src/editor.rs:35-47`: `consume_key` for Cmd+Z/Y/S.
- `app/src/library.rs:27,84`: `Key::Enter`.
- `egui::ComboBox` in `lib.rs:356,411`, `set_panel.rs:42,359`, `style_editor.rs:264,352`, `key_bar.rs:31`.
- `egui::Window` in `style_editor.rs:75`.
- Our code never reads Escape. It only appears in comments: `shortcuts.rs:11`, and `web.rs:9`, where the browser handles Escape for full screen.

## 3. Required changes to reference the current version (what the trial showed)

### 3.1 Trial method

`git clone` of the local repo into `scratchpad/trial/sf`, `phase-1`, then:
- revs bumped (craft-libs `d5b76fe`, egui `6efc3174`, winit `3fd7ae64`);
- `CARGO_TARGET_DIR` in the scratchpad;
- `cargo check --workspace --all-targets` (native, macOS);
- `cargo check --target wasm32-unknown-unknown --keep-going` for the same package set as `xtask wasm` (app plus every layered crate except storage-fs);
- `cargo test --workspace --no-fail-fast`.

### 3.2 Results

**Step 1: manifest-only bump.** Cold native check took 6 min 15 s wall. Every crate except the `serviceflow` app compiled. The app had 13 errors, all name-resolution errors, all in `app/src/lib.rs` and `app/src/shortcuts.rs`:
- `craft_ui::docking::{DockArea, DockContent, DockStyle}` not found; `Layout`, `Node` private; `craft_ui::layout::{SplitAxis, SplitSize}` not found;
- `craft_keymap::egui::Dispatcher` and `craft_keymap::Bindable` not found; `craft_keymap::ui` gone (6 sites);
- `craft_window::decorate` not found.

**Step 2: after fixing those, type errors surfaced:**
- `data_root.rs:55`: `Dialogs::new` now takes `craft_host::Wake` (re-exported as `craft_dialogs::Wake`), not `Arc<dyn Fn>`;
- `data_root.rs:164`: non-exhaustive match, new `Answer::Saved { .. }`;
- `lib.rs:626`: `policy::apply` takes `policy::Frame`, not the old `Frame` from `Choice`.

**Step 3: after those fixes:**
- native `check --all-targets` is clean (no warnings);
- wasm32 check of the app and layered crates is clean (2 min 44 s);
- `cargo test --workspace`: **687 passed, 1 failed**. The failure is `app/tests/shortcuts.rs:198` `the_shortcuts_dialog_lists_the_live_shortcuts`, expected because the dialog was stubbed. All other shortcut and clicker tests passed (`app/tests/shortcuts.rs`, `live.rs`, `single_output.rs`), as did every kittest test that clicks through the former dock panels.

### 3.3 Dependency graph

| | Cargo.lock packages | craft-* crates |
|---|---|---|
| Today (`14d5dbb`) | 447 | 10 |
| Bumped, craft-ui dropped (trial) | 524 | 19 (adds host, behavior, theme, tracked, platform, docpath, xml, appkit, win32, font-os-windows, ui-macros) |
| Bumped, craft-ui kept + craft-menu for the dialog (resolution only, not built) | 611 | 35 |

Duplicates introduced in every variant:
- `skrifa` 0.44 + 0.47, `harfrust` 0.12 + 0.13 and `read-fonts` 0.41/0.43/0.44. Our renderer stays on 0.44/0.12 (ADR-0005); craft-font-catalog moved to 0.47/0.13.
- `objc2` 0.5 + 0.6.

The duplicates cost build time and binary size, which matters for #26 (wasm download) only if they reach the wasm graph. craft-font-catalog is native-only for us, so they should not; this was not measured. A later option is to move render to skrifa 0.47 / harfrust 0.13 to share one copy.

### 3.4 Required changes per file

| File | Change | Effort | Risk | Trial |
|---|---|---|---|---|
| `Cargo.toml` | 10 craft revs to `d5b76fe`; 10 egui patch revs to `6efc3174`; winit to `3fd7ae64` (must move together: egui-winit needs the fork's `with_tool_window`, which matters on Windows); `craft-window` feature `egui` to `ui`; delete unused `craft-fonts-build`; delete `craft-ui` if dropped. Update the comment to say the egui and winit pins move as a pair | XS | Low to compile; **medium at runtime**: new egui fork under the output window, focus, popups and ComboBoxes | done; compiles |
| `app/Cargo.toml` | `craft-keymap` feature `ui` (removed) to `egui`; drop `craft-ui` | XS | Low | done |
| `app/src/shortcuts.rs` | `Bindable` to `CommandDef`. Replace `egui::Dispatcher` with our own loop: `KeyInput::from_egui` + `Matcher::press(&Layout, &Keymap, &Press)`, consuming the event. The trial version (about 20 lines) skips repeats and passes all tests. The removed Dispatcher also dropped the `Text` event of a key that ran a command, learned the keyboard layout from text (non-Latin layouts) and handled web clipboard pairs. A production port should copy that logic from the old `craft-keymap/src/egui.rs` (MIT/Apache, `14d5dbb`), about 80 lines | S | **Medium**: clicker path. Layout learning matters for letter keys B/W/L/C/P/T on non-Latin layouts | partly (simplified) |
| `app/src/lib.rs` dock (`:26-27,53,75-125,284-298`) | Replace `DockArea` with `egui::Panel::left` + nested `Panel::top` + `CentralPanel`. Alternative: the new `craft_ui::patterns::dock::DockArea` with `Bind<Workspace>` + `DockPanels` + `PanelSpec::host_body()`, which per `docs/ui-docking.md` reads `runtime::derived`, i.e. expects the runtime | S | Low. The dock was never persisted; panels lose drag-to-rearrange (unused) | done (plain panels) |
| `app/src/lib.rs` shortcuts dialog (`:57,248,321-347`) | The old `craft_keymap::ui::ShortcutsDialog` is removed. Options: (a) our own small dialog: list from `Keymap` (via `CommandDef` path/label), record one chord from the next `egui::Event::Key`, then `Shortcuts::rebind` (already exists, `lib.rs:344`), plus Reset; (b) `craft_menu::shortcuts::ShortcutsDialog`, which calls `Say::of(ui)` / `Env::of(ui)` (runtime env, `Host`) and pulls craft-ui, craft-quit and craft-window `appkit`. Recommend (a) | M | Medium: (a) is new UI to test; (b) drags the framework in | stubbed |
| `app/src/lib.rs:645-648` | `decorate` to `policy::apply`. **Behaviour trap:** the new `policy::decide_for` defaults to `TitleBarPref::Integrated` (app-drawn bar, decorations off), which serviceFlow does not draw. Pass `TitleBarPref::System`, or drop craft-window and call `.with_decorations(true)`. The old crate decided "desktop frame" everywhere except Wayland | XS | **Medium if missed** (a window with no title bar on Windows and Linux) | done with `TitleBarPref::System`; not run on screen |
| `app/src/data_root.rs:55,171` | `craft_dialogs::Wake::new(..)`; add `Answer::Saved { .. }` arm | XS | Low | done |
| `app/tests/shortcuts.rs:198` | Rewrite for the new dialog | S | Low | fails as expected |
| `xtask/src/layers.rs:63-64` | Add `craft-host`, `craft-menu`, `craft-ui-*`, `craft-behavior`, `craft-platform`, `craft-quit` to `UI_CRATES` if they are ever used (`craft-ui*` as a prefix). Nothing needed for the minimal bump | XS | Low | not run |
| `xtask/tests/broken-workspace/core/Cargo.toml:6` | Rev string in a fixture; update or leave (never built) | XS | None | n/a |
| `.sf-notes/craft-libs.md`, `conventions.md` | Rewrite the pin, the API notes for dock, keymap and window, and the dialogs-not-for-wasm note (still true: the facade marks dialogs native-only) | S | None | n/a |

Unchanged in the trial and compiling as before (compile only):
- craft-text (`linebreak`, `segment`, `bidi`) in render. Note that `linebreak` is now always built; the old feature was removed. We never named it.
- craft-atomic.
- craft-settings (`Settings` impl, `SettingsStore::open`, `Location`).
- craft-i18n.
- craft-font-catalog (`resolve`, `load`).
- `craft_keymap::keymap::overrides_list` (persisted overrides).
- the winit wrapper in `native.rs` against the new winit fork.
- `ViewportCommand::SetMonitor`.

**Total for the minimal bump:** about 1 to 2 days, mostly the dispatcher port and the dialog replacement, then a **repeat of every TODO.md "To test" hardware item that touches input or windows**.

## 4. Would the framework's input handling conflict with ours?

Source: `craft-libs/docs/craft-framework.md` 2.2 (install table) and `crates/ui-contract/src/runtime/keys/route.rs`. All of this applies **only if we call `embed::install`**. The minimal bump above does not, and the trial shows craft-keymap, dialogs, settings and window work without it.

| Our rule | Under the runtime | Verdict |
|---|---|---|
| **Escape unbound** (`shortcuts.rs:11`, conventions) | Escape is routed: to the focused framework stop, else to the window as `Intent::Cancel`; it reaches egui only while one of our own widgets has focus. An unread Cancel does nothing, so the rule could hold technically. But framework dialogs close on Escape, and upstream's planned presenter (`craft-pages` `show`, step 8) and DeckCraft (`show/commands.rs:40`, `default = "Escape"`, "Escape from Presenter View ends the show") follow PowerPoint. Under "behaviour follows the industry original" and "no app workaround", a future shared presenter would fight ADR-level policy | **Conflict in philosophy**; technically avoidable |
| **Clicker keys**: arrows, Space, PageUp/PageDown, also while the search box has focus (`Text:` bindings) | With nothing focused, **plain arrows become a window "nudge" and are marked taken** (`route.rs:141-163`, `Taken::Yes` when no canvas). Our egui-reading dispatcher would then not see Left/Right/Up/Down unless we register our keymap with the runtime (Host commands, read back from `FrameOutput`) or read nudges from `with_window_intents`. Page keys go to a declared canvas. Space activates a focused framework button. "One press per pass": a fast double click on a clicker is spread over frames. Not run, so this is a reading of the code and doc, not an observed failure | **Likely conflict**; would need re-plumbing of all live keys and new tests |
| Operator shortcuts: B/W/L, digits, C/P/T, Shift+B, Cmd+Left/Right | Single letters with nothing focused are not taken by the runtime, but go through its keymap stage. Alt+digit is taken on Windows/Linux for Alt-code entry (we use none). F6/F10 bound by the runtime (we use none) | Low |
| Tab | Bare Tab becomes the framework's window focus order. We have no Tab binding; behaviour would change for the editor's multi-line `TextEdit` unless it keeps Tab | Low to medium (editor UX) |
| Close/quit | Cmd/Ctrl+Q is bound to `window.quit`; `embed::logic` owns the root close path; close is refused under an app-modal layer. Today eframe closes directly and the output viewport's close is ours (`output.rs:199`). We would need a `CloseDecision` that asks about unsaved song and set edits, which is actually a gap today: TODO "Unsaved set edits". The output viewport is "an app's own viewport", which keeps its Escape | Medium; useful only if we wanted framework close handling |
| egui keyboard zoom | Turned off | We do not use it |

Conclusion: the runtime is incompatible in practice with "the clicker always works and Escape never touches the output" unless the whole live-key path is rebuilt on its command board. That is a large change with no operator benefit.

## 5. Optional alignment items

| Item | Decision | Reason |
|---|---|---|
| Craft framework runtime (`embed::install`), `ShellApp`, `AppShell` | **Don't** | Section 4; whole-shell rewrite; Phase 1 is complete |
| `craft` facade ("one dependency, one pin") | **Don't** | It re-exports the framework; its features gate what we can pick per crate anyway. Keep per-crate pins at one rev, as upstream's rule 10 also allows |
| New `craft_ui::patterns::dock::DockArea` | **Don't** | Needs the runtime; we have three fixed panels |
| Theme tokens / design lint (`craft-theme`, `craft-design-lint`, "apps ask for meaning") | **Don't** (revisit if we ever adopt the framework) | Only meaningful with framework components |
| `craft::egui_fork::check_lockfile`-style xtask check that egui and winit come from the pinned fork revs | **Adopt with the bump** | Cheap. Catches the "moved egui without winit, fails on Windows" trap. Implement ourselves (a 20-line Cargo.lock scan) rather than depend on the `craft` facade |
| `craft-mcp-server` / `craft-mcp` (egui-free JSON-RPC/MCP machinery) | **Later (Phase 2 MCP)** | Fits ADR-0001 (commands are the API). DeckCraft rule 18 (refuse to start without `--automation-read-root`/`--automation-write-root`) is a good pattern to copy for our data root. Evaluate at Phase 2 design time |
| `craft-host` `Wake`, `Jobs`/`JobQueue` | **Later, maybe** | `Wake` is forced on us by craft-dialogs. `JobQueue` (cancellable keyed jobs) could suit #27 indexing off the UI thread, but our runtime already owns effects; evaluate in #27 |
| `craft-cloud` (provider contracts, no IO) | **Later, read only** | Phase 2 remote storage stays behind our ADR-0004 traits. Worth reading for vocabulary, not a dependency |
| `craft-settings` browser storage (`LocalStorageFiles`) | **Later** | Would give the web build remembered prefs (today native only). Small, egui-free |
| `craft-platform` file watch (`notify`) | **Don't for now** | Our polling watcher is designed for network shares and sync clients (TODO #13); revisit after hardware tests |
| craft-font-catalog's harfrust 0.13 / skrifa 0.47 | **Later** | Move render to the same versions to drop duplicates; needs the renderer snapshot tests re-run |
| Upstream testing rules (one `tests/it` binary per crate, relational asserts) | **Don't** | Our test layout works; no external gate requires it |
| `craft-common-actions` CI workflows | **Don't** | Tied to `cargo xtask ci` conventions we already have; adds an external moving `@main` dependency |
| Agent standards (`app-agents.md`, RFC process) | **Don't** | Ours (AGENTS.md, ADRs, conventions) are sufficient; we are not a Craft app |

## 6. ADR changes

**ADR-0006 needs rewriting (or a superseding ADR-0008).** Divergences from upstream today:
- It names "`craft-window` (one egui viewport per window, used here for the control window plus the output window)". craft-window no longer manages viewports (`Viewports`/`WindowEvent` removed; `DocumentWindow`/`ViewportWindow` live in the framework shell), and we never used it for the output window anyway.
- It names a `craft-fonts` crate. No such crate exists; `craft-fonts-build` is unused by us.
- Its rationale ("reuse keeps maintenance down... benefits from ArtCraft's active development") assumed libraries. Upstream now defines itself as a framework: apps host a runtime, gaps are fixed upstream only, "no app workaround" (9.1), no shims (9.8). Active development is now a cost for a non-framework consumer.
- "Upgrading means deliberately moving the pinned revision forward": still right, and matches upstream `versioning.md`. Add that egui and winit fork revs move together, and that a bump is followed by the hardware checklist.

Proposed decision text: "We use selected craft-libs crates as libraries: craft-text, -atomic, -i18n, -settings, -dialogs, -keymap (core plus the `egui` conversions), -font-catalog, -window (decision only). We do not install the Craft framework runtime or depend on craft-ui. Input routing (clicker keys, Escape) stays ours. Revisit if we want the design system."

**ADR-0001** (command-driven state): **no change needed.** Upstream's principles agree: "apps own the document; features return edit events; the app applies them to its own undo stack". DeckCraft still routes UI, CLI and MCP through `Session::execute`. If we ever adopt framework components, note that their `EditEvent::{Begin,Update,Commit,Cancel}` map onto our commands. The layering note in ADR-0001 stays as it is.

**ADR-0005** (own renderer): unchanged. Upstream `craft-pages`' presenter is still "planned" (step 8), so nothing replaces our renderer.

**No ADR records the Escape-unbound rule.** It lives only in conventions and a code comment. Given that upstream's direction (PowerPoint behaviour) runs the other way, record it as a short ADR: "Escape never acts on the output; live control keys are dispatched by serviceFlow, not a framework".

## 7. Proposed tickets (in order)

1. **Run the Phase 1 hardware checklist on the current pin** (Opus for planning, human run). Do TODO.md "Windows, displays and hardware" and the clicker items on Mac and Windows 11 before any bump, so results are attributable. No code.
2. **ADR: Escape and live keys are ours** (Sonnet). Short ADR recording that Escape never touches the output and that live and clicker keys are dispatched by serviceFlow. Link from `shortcuts.rs`.
3. **Supersede ADR-0006: craft-libs as libraries, not the framework** (Opus). Text from section 6; update GLOSSARY or `.sf-notes` references to `craft-fonts`; drop the unused `craft-fonts-build` pin.
4. **Own Keyboard Shortcuts dialog on craft-keymap core** (Sonnet). Can land before the bump on the old pin to de-risk. Replace `craft_keymap::ui::ShortcutsDialog`:
   - list commands by path and label from the keymap;
   - record a chord from the next key event;
   - apply with `Policy::Steal`; Reset to defaults; conflicts shown.
   Keep "no shortcut runs while open". Rewrite `app/tests/shortcuts.rs:198`.
5. **Replace craft-ui dock with fixed egui panels** (Sonnet). Can land before the bump. Remove `craft-ui` from the app (`lib.rs:26-27,53,75-125,284-298`); keep panel order and the 0.28 split; resizable panels. All kittest tests that click thumbnails must still pass.
6. **Bump craft-libs to a current main rev, egui/winit forks with it** (Opus).
   - Manifest changes from 3.4; port the dispatcher onto `Matcher` (copy the old Dispatcher's text-drop and layout-learning logic); `Wake`, `Answer::Saved`; `policy::apply` with `TitleBarPref::System`.
   - Add an xtask check that egui and winit in `Cargo.lock` come from the patched revs.
   - Pick the rev at the time (likely past `d5b76fe`) and re-run the trial steps.
7. **Re-run hardware checks after the bump** (human). The input and window items from ticket 1, plus web full screen and Escape on Chrome, Firefox and Safari.
8. **Later, Phase 2 design: evaluate `craft-mcp-server` and the automation-root rule for MCP** (Opus). A design note only, no dependency until decided.
9. **Later: align render on harfrust 0.13 / skrifa 0.47** (Sonnet). Removes the duplicate font stacks; re-run renderer snapshots and #27 timings.

Tickets 4 and 5 are independent and shrink ticket 6 to a mechanical bump. Ticket 6 should not start before ticket 1 is done.

## 8. What was verified and what was not

**Verified by compiling and running tests (macOS, Rust toolchain at `~/.cargo/bin`, throwaway clone, target dir in the scratchpad):**
- The manifest-only bump breaks only the app crate. The exact 13 resolution errors, then 3 type errors, are listed in 3.2.
- After the trial port (fixed panels, Matcher-based dispatch, stubbed dialog, `Wake`, `Answer::Saved`, `policy::apply`):
  - native `cargo check --workspace --all-targets` is clean;
  - the wasm32 check of the `xtask wasm` package set is clean;
  - `cargo test --workspace`: 687 passed, 1 expected failure.
- Lockfile sizes and duplicate versions in 3.3. The 611 figure is resolution only and was not built.

**Not verified:**
- Running the app on any display: window decorations with `TitleBarPref::System`, the output window, `SetMonitor`, the second monitor, cursor hiding.
- Windows, Linux and a real clicker.
- `cargo clippy -D warnings` and `cargo xtask layers` on the trial: the attempts did not run.
- The browser build in a browser, browser tests, and the wasm bundle size.
- Release build times and binary size; #27 timings.
- Runtime behaviour under `embed::install` (section 4 comes from reading `craft-framework.md` 2.2 and `runtime/keys/route.rs`, not from execution). Same for whether `craft_menu::shortcuts::ShortcutsDialog` works without the runtime (its code reads `Env::of`/`Host`, and `Host::of` panics without `Host::install`).
- Whether persisted `config.toml` overrides from the old keymap load unchanged. `overrides_list` still exists and compiles; the `ImportOptions::remembered` shape changed but we do not use import.
- That the simplified trial dispatcher matches the old one on non-Latin keyboard layouts and web clipboard pairs (it does not copy that logic; ticket 6 should).
