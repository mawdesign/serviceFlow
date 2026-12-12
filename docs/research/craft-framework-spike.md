# Craft framework spike: clicker, Escape and live keys

Date: 2026-12-12. Issue #33 (ADR-0008). Branch `spike/craft-framework`, from `phase-1` @ `aed48c0`.

Question: can serviceFlow keep OpenSong's keys with the Craft framework runtime installed?

**Verdict: adopt, with conditions.** Under the runtime every clicker key arrives as the right command, and so does Escape. Live keys act only while serviceFlow has the keyboard. Two places in the runtime's key routing need care on our side; both are listed below. They are written down as exceptions (ADR-0010) for the full move (#35). The real-clicker test on the church PC (#34) is still to come and could change this verdict.

## 1. Revisions

| What | Rev |
|---|---|
| craft-libs (`storytold/craft-libs`, upstream HEAD on 2026-12-12) | `c3592521ec3a15f8f43a05087122e4c26a3f3587` |
| egui fork (`storytold/egui`), every egui crate and eframe | `131f0f905fe8836407e92f2d7a3628133e2bcb6e` |
| winit fork (`storytold/winit`) | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` |

These are later than the reviewed `d5b76fe` / `6efc3174` / `3fd7ae64`: there were 4,689 upstream commits in five days. The fork revs are copied from craft-libs' own `[patch.crates-io]` at that rev. craft-libs also patches `skrifa`, `vello_cpu`, `kurbo` and others with path dependencies in its `vendor/` folder. A consumer cannot copy those, and none is needed: our renderer stays on crates.io `skrifa` 0.44 and `vello_cpu` 0.2.

Cargo.lock grows from 447 to 633 packages, 35 of them `craft-*`. craft-ui now pulls `craft-cloud-ui` without a feature. The duplicates from the impact report remain: `skrifa` 0.44 and 0.47, `harfrust` 0.12 and 0.13, `read-fonts` 0.41, 0.43 and 0.44, and `objc2` 0.5 and 0.6.

## 2. What was done

- **Pin bump.** All craft crates, the egui forks and the winit fork moved together. The unused `craft-fonts-build` was removed. `craft-host` was added for `ShellInfo`.
- **Stopgaps from the impact report:**
  - The craft-ui dock is replaced by fixed egui panels (0.28 split, Set above Library, all resizable).
  - `Dialogs::new` takes `craft_dialogs::Wake`, and the match handles `Answer::Saved`.
  - The control window uses `policy::apply` with `TitleBarPref::System`, so it keeps the system title bar.
  - Key dispatch is our own, on craft-keymap's `Matcher` and `KeyInput::from_egui`.
  - The Keyboard Shortcuts dialog is a read-only list. Rebinding through the dialog is not on this branch, but `rebind` and persisted overrides still work.
- **Runtime installed** (`app/src/framework.rs`, `Hosted<A>`). The desktop app hosts the runtime with the `embed` hooks from `craft-framework.md` 2.2:
  - `craft_ui::install` once, before the first frame;
  - `embed::before_input` in `raw_input_hook`;
  - `embed::logic` in `logic`;
  - `embed::before_ui` in each pass.

  The install spec uses `SystemWindows`, the control window's frame decision and the app id `serviceflow`. The framework's fonts are not installed, so the UI keeps egui's default fonts. The browser build does not host the runtime on this branch.
- **New keys** (ADR-0009, approximated because presentation mode does not exist yet):
  - `.` toggles black, as well as `B`;
  - F5 and Shift+F5 start the presentation, which on this branch means showing the output window;
  - Escape ends the presentation, which on this branch means closing the output window, at once and without asking. The live slide and the black, blank and logo state are left as they are.

## 3. Tests (harness under the runtime)

`app/tests/framework_keys.rs` runs the control window as the desktop runs it. kittest's eframe harness calls `raw_input_hook`, `logic` and `ui` on `Hosted<ControlWindow>`, so every frame goes through the runtime's hooks. Each test presses a key and checks what the engine or the window did:

| Key | Arrives as | Test |
|---|---|---|
| Page Down / Page Up | next / previous slide | `page_down_and_page_up_step_through_the_slides` |
| Right, Down / Left, Up (nothing focused) | next / previous slide | `right_and_down_go_forward_and_left_and_up_go_back_with_nothing_focused` |
| Right / Left, Page Down (after clicking a button) | next / previous slide | `the_clicker_keys_still_work_after_a_button_was_clicked` |
| Space | next slide | `space_goes_forward` |
| B, `.` | toggle black | `b_and_full_stop_toggle_black` |
| F5, Shift+F5 | start presentation (output shown) | `f5_and_shift_f5_start_the_presentation` |
| Escape (nothing focused) | end presentation (output closed), live slide kept | `escape_reaches_serviceflow_and_ends_the_presentation_with_nothing_focused` |
| Escape (a button focused) | end presentation | `escape_ends_the_presentation_after_a_button_was_clicked` |
| Page keys / letters / Escape in the search box | Page keys work; B does nothing; Escape leaves the field and does not end the presentation | `page_keys_work_while_the_search_box_has_the_keyboard_but_letters_and_escape_do_not` |
| Two presses in one frame | both arrive (runtime paces them over passes) | `two_presses_in_one_frame_both_arrive` |
| Every live key with the window unfocused | nothing; works again on refocus | `live_keys_do_nothing_while_serviceflow_does_not_have_the_keyboard` |

The earlier tests (`shortcuts.rs`, `live.rs` and others) still run without the runtime and still pass.

On macOS, `cargo xtask ci` passes: fmt, clippy `-D warnings`, test, layers and the wasm check. `cargo test --workspace` ran 699 tests, all passed. The browser-test step was skipped locally because `wasm-bindgen-test-runner` is not installed. The first ci run had one failure, in `app/tests/library.rs`: the test looked up the dock's "Library" tab label, which the fixed panels no longer had. A "Library" heading was added to the panel, and the rerun passed.

The app was not started on a screen during the spike. Window decorations, a real output window, the second monitor and the Windows build are all left for #34.

Limits of the harness:
- kittest has one OS window, so the output window is embedded in the root window and its own key path (a separate viewport pass) is not exercised. Escape and the arrows in the output window are read by the same code (`show_window` calls `commands` and `window_commands`), but only a real run proves it (#34).
- "Focus" here means the window's `RawInput::focused`. On a real desktop the OS does not send keys to an unfocused window anyway. The check in `Shortcuts` is a second guard.

## 4. What the runtime does to our keys (observed)

1. **Escape is not swallowed.**
   - With nothing focused, the runtime turns Escape into the window's `Intent::Cancel`. serviceFlow reads it last in its UI with `keys::with_window_intents`.
   - With one of our own widgets focused (a clicked button), Escape stays in egui's input and our dispatcher reads it there.

   We need both paths.
2. **Arrows are reported twice.** With nothing focused, and no canvas declared, the runtime reports each arrow as the window's nudge, and the press also stays in egui's input. A naive reader would advance two slides per press: the first run of the test failed with exactly that. `Shortcuts` remembers the arrows it ran from egui's input in that pass, and drops the matching nudge.
3. **Escape in a text field arrives late.** egui and the runtime drop the search box's focus on Escape, and the Escape then still reaches serviceFlow in the next pass, with nothing focused. Without a guard, the Escape that leaves the search box would also end the presentation. `Shortcuts` treats Escape as the field's for 0.5 s after a text field lets go without a click or another key.
4. **Page keys, Space, letters, digits and F5** are left in egui's input when nothing is focused and no canvas is declared, and our dispatcher reads them as before.
5. **Input pacing:** two presses in one frame are spread over later passes. Both still arrive.

Not observed (no display, no Windows, no clicker): window decorations, the output window as a real second viewport, `before_ui`'s Windows hit-test routing on a window with system decorations, Alt+digit, and Tab in the song editor (the runtime now owns bare Tab).

## 5. Exceptions needed (ADR-0010)

Each is an OpenSong habit (rank 2) or a live-service safety point (rank 3) where the framework's default differs:

1. **Our keys stay ours, at window level.** serviceFlow reads clicker keys from egui's input and from the window intents, instead of registering them on the runtime's command board (`CommandInput::catalog`). The board would route arrows to a canvas or a nudge before any command (`route.rs`), which is the conflict the impact report predicted. The framework-native alternative is to declare the slide area as a host canvas (`focus::host_canvas`) with no nudge modifiers, and to register the catalog. That is the clean path for #35, but it is untested.
2. **Escape ends the presentation** (ADR-0009) while upstream gives Escape to dialogs and framework stops first. This matches upstream's direction (PowerPoint, DeckCraft's presenter), so it is an alignment rather than a conflict. Our only addition is the text-field guard in section 4.3.
3. **Keys only while serviceFlow has the keyboard.** This needs no exception: the runtime adds no global hotkeys.

## 6. Effort to finish the move (#35)

| Work | Size |
|---|---|
| Keyboard Shortcuts dialog with recording, reset and conflicts: our own, or `craft_menu::shortcuts` once the catalog is on the runtime | M |
| Put the live catalog on the runtime (`AppCatalog`), declare the slide grid and output as a host canvas, and drop the double-arrow and late-Escape workarounds if the canvas route makes them unnecessary | M |
| Port the old dispatcher's text-drop, layout learning (letter keys on non-Latin layouts) and web clipboard handling, or get them from the board | S |
| `CloseDecision` that asks about unsaved song and set edits (closes the TODO "Unsaved set edits" gap) | S |
| Real presentation mode (ADR-0009, Phase 1 roadmap item 2): F5 and Escape start and end it instead of opening and closing the output | M, separate ticket |
| Browser build hosting the runtime (`start_web` or the hooks in `web.rs`), and browser tests | S–M |
| xtask: lockfile check that egui and winit come from the pinned fork revs; update `UI_CRATES` | XS |
| Docs: `.sf-notes` craft-libs notes, ADR-0006/0008 consequences, README | S |
| Repeat the TODO.md hardware checklist on the new stack | human, 1 session |

Total: about 3–5 days of agent work plus one hardware session. The pin moves several times a day upstream. Bump at the start of #35 and once at the end, not continuously.

## 7. Verdict

**Adopt (ADR-0008 stands)**, subject to #34 passing on the church's Windows 10 PC with a real clicker. The runtime let every live key through, and Escape reaches us. The two workarounds are small and contained in `app/src/shortcuts.rs`, and #35 should try to remove them by using the runtime's own canvas route.

Revisit and stay on selected crates if #34 shows any of these:
- clicker keys lost or doubled in the output window;
- a broken title bar or window behaviour on Windows 10;
- Escape not reaching serviceFlow in the output window.
