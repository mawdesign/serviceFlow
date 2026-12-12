//! Spike #33: the clicker and live keys under the Craft framework runtime (ADR-0008).
//!
//! The control window runs as the desktop app runs it: hosted on the runtime through the `embed`
//! hooks (`serviceflow::framework::Hosted`), which kittest's eframe harness calls each frame
//! (`raw_input_hook`, `logic`, `ui`). Each test presses a key and checks that it arrived as the
//! right command, by what the engine or the window did with it.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serviceflow::ControlWindow;
use serviceflow::framework::{Hosted, headless_spec};
use serviceflow_core::command::Command;
use serviceflow_core::ids::SongId;
use serviceflow_core::state::OutputMode;
use serviceflow_runtime::Driver;
use serviceflow_storage_memory::MemoryStorage;
use serviceflow_testkit::opensong_data_root;

type App = Hosted<ControlWindow<MemoryStorage>>;

fn harness(song: &str) -> Harness<'static, App> {
    let mut driver = Driver::new(MemoryStorage::from_data_root(&opensong_data_root()).unwrap());
    driver.send(Command::OpenSong(SongId::new(song)));
    let window = ControlWindow::new(driver);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .allow_missing_glyphs()
        .build_eframe(move |cc| Hosted::install(&cc.egui_ctx, headless_spec(), window).expect("a fresh context takes the runtime"));
    harness.run();
    harness
}

fn live_index(harness: &Harness<'_, App>) -> Option<usize> {
    harness.state().inner().state().output.live.as_ref().map(|l| l.index)
}

fn mode(harness: &Harness<'_, App>) -> OutputMode {
    harness.state().inner().state().output.mode
}

fn output_open(harness: &Harness<'_, App>) -> bool {
    harness.state().inner().output_open()
}

fn press(harness: &mut Harness<'_, App>, key: Key) {
    harness.key_press(key);
    harness.run();
}

#[test]
fn page_down_and_page_up_step_through_the_slides() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::PageDown);
    assert_eq!(live_index(&harness), Some(0));
    press(&mut harness, Key::PageDown);
    assert_eq!(live_index(&harness), Some(1));
    press(&mut harness, Key::PageUp);
    assert_eq!(live_index(&harness), Some(0));
}

#[test]
fn right_and_down_go_forward_and_left_and_up_go_back_with_nothing_focused() {
    // With nothing focused the runtime takes the arrows as the window's nudge; they still arrive.
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(live_index(&harness), Some(0));
    press(&mut harness, Key::ArrowDown);
    assert_eq!(live_index(&harness), Some(1));
    press(&mut harness, Key::ArrowRight);
    assert_eq!(live_index(&harness), Some(2));
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(live_index(&harness), Some(1));
    press(&mut harness, Key::ArrowUp);
    assert_eq!(live_index(&harness), Some(0));
}

#[test]
fn space_goes_forward() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::Space);
    assert_eq!(live_index(&harness), Some(0));
}

#[test]
fn b_and_full_stop_toggle_black() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::PageDown);
    press(&mut harness, Key::B);
    assert_eq!(mode(&harness), OutputMode::Black);
    press(&mut harness, Key::B);
    assert_eq!(mode(&harness), OutputMode::Normal);
    press(&mut harness, Key::Period);
    assert_eq!(mode(&harness), OutputMode::Black);
    press(&mut harness, Key::Period);
    assert_eq!(mode(&harness), OutputMode::Normal);
}

#[test]
fn f5_and_shift_f5_start_the_presentation() {
    let mut harness = harness("It Is Well With My Soul");
    assert!(!output_open(&harness));
    press(&mut harness, Key::F5);
    assert!(output_open(&harness), "F5 shows the output");

    let mut harness = self::harness("It Is Well With My Soul");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::F5);
    harness.run();
    assert!(output_open(&harness), "Shift+F5 shows the output");
}

#[test]
fn escape_reaches_serviceflow_and_ends_the_presentation_with_nothing_focused() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::F5);
    press(&mut harness, Key::PageDown);
    assert!(output_open(&harness));
    press(&mut harness, Key::Escape);
    assert!(!output_open(&harness), "Escape is not swallowed by the runtime: it ends the presentation");
    // Ending the presentation does not touch what is live.
    assert_eq!(live_index(&harness), Some(0));
}

#[test]
fn escape_ends_the_presentation_after_a_button_was_clicked() {
    // A clicked button keeps egui's focus; the runtime then leaves Escape in egui's input.
    let mut harness = harness("It Is Well With My Soul");
    harness.get_by_label("Show output").click();
    harness.run();
    assert!(output_open(&harness));
    press(&mut harness, Key::Escape);
    assert!(!output_open(&harness));
}

#[test]
fn the_clicker_keys_still_work_after_a_button_was_clicked() {
    let mut harness = harness("It Is Well With My Soul");
    harness.get_by_label("Next").click();
    harness.run();
    assert_eq!(live_index(&harness), Some(0));
    press(&mut harness, Key::PageDown);
    assert_eq!(live_index(&harness), Some(1));
    press(&mut harness, Key::ArrowRight);
    assert_eq!(live_index(&harness), Some(2), "Right still goes forward with a button focused");
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(live_index(&harness), Some(1), "Left still goes back with a button focused");
}

#[test]
fn page_keys_work_while_the_search_box_has_the_keyboard_but_letters_and_escape_do_not() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::F5);
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    press(&mut harness, Key::B);
    assert_eq!(live_index(&harness), None);
    assert_ne!(mode(&harness), OutputMode::Black);
    press(&mut harness, Key::PageDown);
    assert_eq!(live_index(&harness), Some(0));
    // Escape leaves the search box; it does not end the presentation while typing.
    press(&mut harness, Key::Escape);
    assert!(output_open(&harness));
}

#[test]
fn two_presses_in_one_frame_both_arrive() {
    // The runtime spreads several presses in one frame over the next passes; none is lost.
    let mut harness = harness("It Is Well With My Soul");
    harness.key_press(Key::PageDown);
    harness.key_press(Key::PageDown);
    harness.run();
    assert_eq!(live_index(&harness), Some(1));
}

#[test]
fn live_keys_do_nothing_while_serviceflow_does_not_have_the_keyboard() {
    let mut harness = harness("It Is Well With My Soul");
    press(&mut harness, Key::F5);
    harness.input_mut().focused = false;
    for key in [Key::PageDown, Key::ArrowRight, Key::Space, Key::B, Key::Period, Key::Escape] {
        press(&mut harness, key);
    }
    assert_eq!(live_index(&harness), None);
    assert_ne!(mode(&harness), OutputMode::Black);
    assert!(output_open(&harness));
    harness.input_mut().focused = true;
    press(&mut harness, Key::PageDown);
    assert_eq!(live_index(&harness), Some(0), "with the keyboard back, the keys work again");
}
