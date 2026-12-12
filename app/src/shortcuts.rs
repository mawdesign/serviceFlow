//! Keyboard and clicker control of the live slide, through craft-keymap.
//!
//! Every shortcut is a catalog entry with default bindings; the operator rebinds them and the
//! changes persist as `Prefs::shortcuts`. Command ids map to what they do in [`command_for`].
//!
//! A clicker remote sends arrow keys, Space or PageUp/PageDown, and often `B` or `.` for black and
//! F5, Shift+F5 and Escape for starting and ending the show. PageUp/PageDown also work while a text
//! field has the keyboard (the `Text:` bindings), so a remote works with the search box focused.
//! Plain keys otherwise wait while typing.
//!
//! Spike (#33, ADR-0009): Escape ends the presentation, which on this branch closes the output
//! window, at once and without confirmation. F5 and Shift+F5 start it (show the output).
//!
//! Under the Craft framework runtime (`crate::framework`) the keys reach serviceFlow two ways:
//! - the runtime leaves most presses in egui's input, and [`Shortcuts::commands`] reads them there;
//! - with nothing focused it takes Escape (`Intent::Cancel`) and the arrows (a nudge) for the
//!   window, and [`Shortcuts::window_commands`] reads those, last in the UI, through
//!   `with_window_intents`.
//!
//! Live keys act only while one of serviceFlow's windows has the operating system's keyboard focus.

use craft_keymap::{
    Active, Binding, CommandDef, CommandRef, Key, KeyInput, Keymap, Layout, Matcher, Mods, Overrides, Platform, Policy, Press, Scope, Scopes,
};
use serde_json::json;
use serviceflow_core::command::Command;

use crate::tl;

/// The context that is active while a text field has the keyboard.
const TEXT: &str = "Text";

/// What a live shortcut does.
#[derive(Debug, Clone, PartialEq)]
pub enum Live {
    /// An engine command.
    Engine(Command),
    /// Start the presentation: show the output (F5, Shift+F5).
    StartPresentation,
    /// End the presentation: close the output, at once (Escape, ADR-0009).
    EndPresentation,
}

/// Sections that have a key of their own: the number keys, then the section types.
const SECTION_KEYS: &[(&str, &str)] = &[
    ("1", "Jump to verse 1"),
    ("2", "Jump to verse 2"),
    ("3", "Jump to verse 3"),
    ("4", "Jump to verse 4"),
    ("5", "Jump to verse 5"),
    ("6", "Jump to verse 6"),
    ("7", "Jump to verse 7"),
    ("8", "Jump to verse 8"),
    ("9", "Jump to verse 9"),
    ("C", "Jump to the chorus"),
    ("P", "Jump to the pre-chorus"),
    ("T", "Jump to the tag"),
];

/// The section jump command for `token`.
pub fn section_jump(token: &str) -> CommandRef {
    CommandRef::with_params("section.jump", json!({ "token": token }))
}

fn catalog() -> Vec<CommandDef> {
    let key = |text: &str| Binding::parse(text).unwrap_or_else(|_| unreachable!("default binding {text:?} parses"));
    let live = |command: CommandRef, label: &str, keys: &[&str]| {
        let mut def = CommandDef::new(command, label, Scope::app()).with_path(vec![tl!("Live").to_string(), label.to_string()]);
        for k in keys {
            def = def.with_default(key(k));
        }
        def
    };
    let mut catalog = vec![
        live(CommandRef::new("slide.next"), tl!("Next slide"), &["Right", "Down", "Space", "PageDown", "Text: PageDown"]),
        live(CommandRef::new("slide.previous"), tl!("Previous slide"), &["Left", "Up", "PageUp", "Text: PageUp"]),
        live(CommandRef::new("item.next"), tl!("Next set item"), &["Cmd+Right"]),
        live(CommandRef::new("item.previous"), tl!("Previous set item"), &["Cmd+Left"]),
        live(CommandRef::new("output.black"), tl!("Toggle black"), &["B", "."]),
        live(CommandRef::new("output.blank"), tl!("Toggle blank"), &["W"]),
        live(CommandRef::new("output.logo"), tl!("Toggle logo"), &["L"]),
        live(CommandRef::new("presentation.start"), tl!("Start the presentation"), &["F5", "Shift+F5"]),
        live(CommandRef::new("presentation.end"), tl!("End the presentation"), &["Escape"]),
    ];
    for (token, label) in SECTION_KEYS {
        catalog.push(live(section_jump(token), tl!(*label), &[token]));
    }
    // B is black, so the bridge takes Shift+B.
    catalog.push(live(section_jump("B"), tl!("Jump to the bridge"), &["Shift+B"]));
    catalog
}

/// What a shortcut does, if it is one of ours.
pub fn command_for(command: &CommandRef) -> Option<Live> {
    Some(Live::Engine(match command.id.as_str() {
        "slide.next" => Command::NextSlide,
        "slide.previous" => Command::PreviousSlide,
        "item.next" => Command::NextItem,
        "item.previous" => Command::PreviousItem,
        "output.black" => Command::ToggleBlack,
        "output.blank" => Command::ToggleBlank,
        "output.logo" => Command::ToggleLogo,
        "section.jump" => Command::JumpToSection { token: command.params.get("token")?.as_str()?.to_owned() },
        "presentation.start" => return Some(Live::StartPresentation),
        "presentation.end" => return Some(Live::EndPresentation),
        _ => return None,
    }))
}

/// The keymap and the matcher that reads each frame's key presses against it.
pub struct Shortcuts {
    keymap: Keymap,
    matcher: Matcher,
    layout: Layout,
    platform: Platform,
    /// What each window's last pass left for the next.
    views: std::collections::HashMap<egui::ViewportId, ViewKeys>,
}

/// The key state of one window (viewport).
#[derive(Default)]
struct ViewKeys {
    /// A text field had the keyboard in the last pass. egui drops a text field's focus on Escape
    /// before the pass runs, so the Escape that left the search box would otherwise end the
    /// presentation too.
    was_typing: bool,
    /// A text field lost the keyboard without a click or another key, at this time: the Escape
    /// that left it is the field's. Under the runtime that Escape reaches serviceFlow a pass after
    /// the field let go (spike finding), so Escape is the field's until another key, a click, or half a second later.
    left_text_field: Option<f64>,
    /// The pass's time and the arrow presses it ran from egui's input. The runtime may also report
    /// the same press as the window's nudge; it runs once.
    ran_arrows: (f64, Vec<(Key, Mods)>),
}

impl Shortcuts {
    pub fn new(overrides: Overrides) -> Self {
        let platform = Platform::current();
        Self { keymap: Self::build(platform, overrides), matcher: Matcher::new(), layout: Layout::new(), platform, views: Default::default() }
    }

    fn build(platform: Platform, overrides: Overrides) -> Keymap {
        Keymap::new(catalog(), Scopes::new().with_context(TEXT), platform).with_overrides(overrides)
    }

    pub fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    pub fn keymap_mut(&mut self) -> &mut Keymap {
        &mut self.keymap
    }

    /// The operator's changes to the defaults, for storing.
    pub fn overrides(&self) -> &Overrides {
        self.keymap.overrides()
    }

    /// Replace the bindings of `command`, taking the keys from whatever else held them.
    pub fn rebind(&mut self, command: &CommandRef, keys: &[&str]) -> bool {
        let bindings: Option<Vec<Binding>> = keys.iter().map(|k| Binding::parse(k).ok()).collect();
        let Some(bindings) = bindings else { return false };
        self.keymap.set_bindings(command, bindings, Policy::Steal).is_ok()
    }

    /// The live actions for the keys pressed this frame in the current viewport, as egui has them.
    /// The presses that run something are consumed, with the text they typed, so widgets (a focused
    /// button reacts to Space) do not also act on them. Repeats of a held key run nothing.
    pub fn commands(&mut self, ctx: &egui::Context) -> Vec<Live> {
        let platform = craft_keymap::egui::platform(ctx);
        if platform != self.platform {
            // The browser reports its operating system only once the first frame starts.
            self.platform = platform;
            self.keymap = Self::build(platform, self.keymap.overrides().clone());
        }
        if !ctx.input(|i| i.focused) {
            // Keys only count while one of our windows has the keyboard.
            return Vec::new();
        }
        let typing = ctx.egui_wants_keyboard_input();
        let Self { keymap, matcher, layout, views, .. } = self;
        let view = views.entry(ctx.viewport_id()).or_default();
        let (now, clicked, other_key) = ctx.input(|i| {
            let other_key = i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, .. } if *key != egui::Key::Escape));
            (i.time, i.pointer.any_pressed(), other_key)
        });
        if std::mem::replace(&mut view.was_typing, typing) && !typing && !clicked && !other_key {
            view.left_text_field = Some(now);
        }
        if view.left_text_field.is_some_and(|at| other_key || clicked || now - at > 0.5) {
            view.left_text_field = None;
        }
        let left_text_field = view.left_text_field;
        let ran_arrows = &mut view.ran_arrows;
        let contexts: &[&str] = if typing { &[TEXT] } else { &[] };
        let active = Active { panel: None, contexts, typing };
        let mut found = Vec::new();
        ctx.input_mut(|input| {
            let now = input.time;
            if ran_arrows.0 != now {
                *ran_arrows = (now, Vec::new());
            }
            let events = std::mem::take(&mut input.events);
            let mut kept = Vec::with_capacity(events.len());
            // The text a press typed comes right after it; it goes with the press.
            let mut drop_text = false;
            for event in events {
                match &event {
                    egui::Event::Key { pressed: true, repeat, .. } => {
                        drop_text = false;
                        if let Some(key_input) = KeyInput::from_egui(&event, platform) {
                            let press = Press { input: &key_input, repeat: *repeat, now, active: &active, outer: &[] };
                            let hit = if *repeat { None } else { matcher.press(layout, keymap, &press) };
                            if key_input.typed == Some(Key::Escape) && left_text_field.is_some() {
                                // That Escape left the text field; it is the field's.
                                kept.push(event);
                                continue;
                            }
                            if let Some(live) = hit.and_then(|hit| command_for(&hit.command)) {
                                if let Some(key @ (Key::Left | Key::Right | Key::Up | Key::Down)) = key_input.typed {
                                    ran_arrows.1.push((key, key_input.mods));
                                }
                                found.push(live);
                                drop_text = true;
                                continue;
                            }
                        }
                        kept.push(event);
                    }
                    egui::Event::Text(_) if drop_text => drop_text = false,
                    _ => kept.push(event),
                }
            }
            input.events = kept;
        });
        found
    }

    /// The live actions for the window keys the framework runtime took for this viewport and no
    /// component used: Escape (`Intent::Cancel`) and the arrows (a nudge). Call last in the UI.
    /// Without the runtime there are none.
    pub fn window_commands(&mut self, ctx: &egui::Context) -> Vec<Live> {
        use craft_ui::runtime::keys::{Intent, with_window_intents};
        if !ctx.input(|i| i.focused) {
            return Vec::new();
        }
        let mut found = Vec::new();
        let Self { keymap, matcher, layout, views, .. } = self;
        let view = views.entry(ctx.viewport_id()).or_default();
        let now = ctx.input(|i| i.time);
        let ran_arrows: &[(Key, Mods)] = if view.ran_arrows.0 == now { &view.ran_arrows.1 } else { &[] };
        let left_text_field = view.left_text_field;
        with_window_intents(ctx, false, |intents| {
            let mut took = false;
            if intents.take(Intent::Cancel) {
                took = true;
                if left_text_field.is_none() {
                    found.extend(Self::run(matcher, layout, keymap, Key::Escape, Mods::NONE, now));
                }
            }
            if let Some((direction, mods)) = intents.take_nudge() {
                took = true;
                let key = if direction.x > 0.0 {
                    Key::Right
                } else if direction.x < 0.0 {
                    Key::Left
                } else if direction.y > 0.0 {
                    Key::Down
                } else {
                    Key::Up
                };
                // Run it unless egui's input still had the press and it ran from there.
                if !ran_arrows.contains(&(key, mods)) {
                    found.extend(Self::run(matcher, layout, keymap, key, mods, now));
                }
            }
            took
        });
        found
    }

    /// What a press of `key` with `mods`, which the runtime took from egui, runs in our keymap.
    fn run(matcher: &mut Matcher, layout: &Layout, keymap: &Keymap, key: Key, mods: Mods, now: f64) -> Option<Live> {
        let mut input = KeyInput::new(mods);
        input.typed = Some(key);
        input.physical = Some(key);
        let press = Press { input: &input, repeat: false, now, active: &Active::NONE, outer: &[] };
        matcher.press(layout, keymap, &press).and_then(|hit| command_for(&hit.command))
    }
}
