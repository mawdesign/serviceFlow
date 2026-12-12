//! The serviceFlow egui shell, shared by the desktop and browser builds.
//!
//! The shell is thin (ADR-0001): each frame it pumps the runtime, reads one immutable state
//! snapshot, draws it, and turns operator actions into commands.

#[cfg(not(target_arch = "wasm32"))]
pub mod data_root;
pub mod editor;
pub mod files;
pub mod fonts;
pub mod framework;
pub mod i18n;
pub mod key_bar;
pub mod library;
pub mod monitors;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
pub mod output;
pub mod prefs;
pub mod set_panel;
pub mod shortcuts;
pub mod style_editor;
pub mod thumbnails;
#[cfg(target_arch = "wasm32")]
pub mod web;

use serviceflow_core::command::{Command, ImportTrigger};
use serviceflow_core::song::LanguageMode;
use serviceflow_core::state::{OutputId, OutputMode, Problem, State};
use serviceflow_core::style_edit::StyleTarget;
use serviceflow_render::Size;
use serviceflow_runtime::Driver;
use serviceflow_storage::Storage;

use monitors::{MonitorChoice, MonitorInfo, Monitors};
use output::OutputFrame;
use prefs::Prefs;

/// The control window: where the operator builds and runs the service.
pub struct ControlWindow<S> {
    driver: Driver<S>,
    thumbnails: thumbnails::Thumbnails,
    /// The small monitor in the control window.
    mirror: OutputFrame,
    /// The output window's frame ([`OutputId::Window`]).
    output_frame: OutputFrame,
    output_open: bool,
    monitors: Monitors,
    prefs: Prefs,
    save_prefs: Option<SavePrefs>,
    library: library::LibraryView,
    shortcuts: shortcuts::Shortcuts,
    /// The Keyboard Shortcuts list is open.
    shortcuts_dialog: bool,
    /// The slides panel shows the song editor instead of the slide grid. UI-only state.
    editing: bool,
    files: files::FileActions,
    set_view: set_panel::SetView,
    style_editor: style_editor::StyleEditor,
    /// One screen only (the browser): the output takes over the whole window while it is shown.
    single_output: bool,
}

/// The control window's panels: Set and Library on the left, Slides in the centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Panel {
    Library,
    Set,
    Slides,
}

/// The panels' bodies, borrowing what one frame needs.
struct Panels<'a> {
    state: &'a State,
    thumbnails: &'a mut thumbnails::Thumbnails,
    library: &'a mut library::LibraryView,
    editing: &'a mut bool,
    files: &'a mut files::FileActions,
    set_view: &'a mut set_panel::SetView,
    commands: &'a mut Vec<Command>,
}

impl Panels<'_> {
    fn body(&mut self, ui: &mut egui::Ui, panel: Panel) {
        match panel {
            Panel::Library => {
                ui.label(egui::RichText::new(tl!("Library")).strong());
                ui.horizontal_wrapped(|ui| {
                    self.files.tidy_button(ui, self.state, self.commands);
                });
                self.files.new_song(ui, self.state, self.commands);
                self.library.ui(ui, self.state, self.commands);
            }
            Panel::Set => self.set_view.ui(ui, self.state, self.commands),
            Panel::Slides if *self.editing => *self.editing = !editor::ui(ui, self.state, self.thumbnails, self.commands),
            Panel::Slides => slides(ui, self.state, self.thumbnails, self.editing, self.files, self.set_view, self.commands),
        }
    }

    /// The three panels in fixed places: the 0.28 split of the former dock, Set above Library.
    fn show(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width() * 0.28;
        egui::Panel::left("set and library").resizable(true).default_size(width).show(ui, |ui| {
            let height = ui.available_height() * 0.5;
            egui::Panel::top("set").resizable(true).default_size(height).show(ui, |ui| self.body(ui, Panel::Set));
            egui::CentralPanel::default().show(ui, |ui| self.body(ui, Panel::Library));
        });
        egui::CentralPanel::default().show(ui, |ui| self.body(ui, Panel::Slides));
    }
}

/// Called with the preferences whenever the operator changes them.
type SavePrefs = Box<dyn FnMut(&Prefs)>;

/// Thumbnail width in points; thumbnails are 16:9.
const THUMBNAIL_WIDTH: f32 = 240.0;
/// Width in points of the output monitor in the control window.
const MIRROR_WIDTH: f32 = 320.0;

impl<S: Storage + 'static> ControlWindow<S> {
    pub fn new(mut driver: Driver<S>) -> Self {
        // Start listing and indexing the library in the background; the window is usable meanwhile.
        driver.send(Command::RefreshLibrary);
        driver.send(Command::RefreshSets);
        // First run: slides look like the congregation's OpenSong from the start.
        driver.send(Command::ImportOpenSongStyles { trigger: ImportTrigger::FirstRun });
        // And behave like it: logo, output monitor, initial mode, transitions, thumbnail colours.
        driver.send(Command::ImportOpenSongSettings { trigger: ImportTrigger::FirstRun });
        Self {
            driver,
            thumbnails: thumbnails::Thumbnails::default(),
            mirror: OutputFrame::new("output monitor", OutputId::Monitor),
            output_frame: OutputFrame::new("output window", OutputId::Window),
            output_open: false,
            monitors: Monitors::default(),
            prefs: Prefs::default(),
            save_prefs: None,
            library: library::LibraryView::default(),
            shortcuts: shortcuts::Shortcuts::new(Default::default()),
            shortcuts_dialog: false,
            editing: false,
            files: files::FileActions::default(),
            set_view: set_panel::SetView::default(),
            style_editor: style_editor::StyleEditor::default(),
            single_output: false,
        }
    }

    /// One screen only, as in the browser (spec: no dual-screen there): "Show output" fills the
    /// whole window with the output instead of opening a second one.
    pub fn with_single_output(mut self) -> Self {
        self.single_output = true;
        self
    }

    /// Whether the output is shown.
    pub fn output_open(&self) -> bool {
        self.output_open
    }

    /// Stop showing the output (the browser left full screen).
    pub fn close_output(&mut self) {
        self.output_open = false;
    }

    /// Share the monitor list that the native event loop keeps up to date.
    pub fn with_monitors(mut self, monitors: Monitors) -> Self {
        self.monitors = monitors;
        self
    }

    /// Start from remembered preferences; `save` is called with them whenever they change.
    pub fn with_prefs(mut self, prefs: Prefs, save: impl FnMut(&Prefs) + 'static) -> Self {
        self.shortcuts = shortcuts::Shortcuts::new(prefs.shortcuts.clone());
        self.prefs = prefs;
        self.save_prefs = Some(Box::new(save));
        self
    }

    /// The current state snapshot.
    pub fn state(&self) -> std::sync::Arc<State> {
        self.driver.snapshot()
    }

    /// The runtime behind the window, to send commands to it.
    pub fn driver(&mut self) -> &mut Driver<S> {
        &mut self.driver
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // Tell the engine the time first, so what this frame's commands start is timed from now.
        let now = std::time::Duration::from_secs_f64(ui.ctx().input(|i| i.time));
        self.driver.tick(now);
        self.driver.pump();
        // The live item's slides advance by themselves: wake up when the next one is due.
        if let Some(due) = self.driver.snapshot().auto_advance_due() {
            ui.ctx().request_repaint_after(due.saturating_sub(now));
        }
        if !self.driver.is_idle() {
            // Storage results arrive outside frames; keep pumping until they are in.
            ui.ctx().request_repaint();
        } else {
            // Changes made on disk by other programs arrive on their own: look again soon.
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        if self.single_output && self.output_open {
            self.output_open = output::show_in_place(ui, &mut self.output_frame, &mut self.shortcuts, &mut self.driver);
            return;
        }
        let keys = self.shortcuts.commands(ui.ctx());
        let monitors = self.monitors.lock().map(|m| m.clone()).unwrap_or_default();

        // Run keyboard commands first so this frame already draws their result.
        let sent = !keys.is_empty();
        let mut commands = Vec::new();
        self.run_live(keys, &mut commands);
        for command in commands.drain(..) {
            self.driver.send(command);
        }
        let state = self.driver.snapshot();

        egui::Panel::top("live controls").show(ui, |ui| {
            // Wraps on narrow windows, so no control falls off the end.
            ui.horizontal_wrapped(|ui| {
                ui.heading(tl!("serviceFlow"));
                ui.separator();
                live_buttons(ui, &state, &mut commands);
                ui.separator();
                self.output_controls(ui, &monitors, state.output_settings.monitor);
                ui.separator();
                if ui.button(tl!("Keyboard shortcuts…")).clicked() {
                    self.shortcuts_dialog = true;
                }
                if ui.button(tl!("Edit default style")).clicked() {
                    self.style_editor.open(StyleTarget::Default, &mut commands);
                }
                // A set item that pushes its own style (a style item) has one to edit.
                let selected = state.set.as_ref().and_then(|s| s.selected.filter(|i| s.set.items.get(*i).is_some_and(|item| item.style.is_some())));
                if ui.add_enabled(selected.is_some(), egui::Button::new(tl!("Edit item style"))).clicked()
                    && let Some(index) = selected
                {
                    self.style_editor.open(StyleTarget::Item(index), &mut commands);
                }
                if ui.button(tl!("Re-import styles from OpenSong")).clicked() {
                    commands.push(Command::ImportOpenSongStyles { trigger: ImportTrigger::Manual });
                    commands.push(Command::ImportOpenSongSettings { trigger: ImportTrigger::Manual });
                }
            });
        });
        egui::Panel::right("output monitor").show(ui, |ui| {
            ui.label(egui::RichText::new(tl!("Output monitor")).strong());
            let size = egui::vec2(MIRROR_WIDTH, MIRROR_WIDTH * 9.0 / 16.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            self.mirror.paint(ui, rect, &state);
            ui.label(match state.output.mode {
                OutputMode::Normal => "",
                OutputMode::Blank => tl!("Blank"),
                OutputMode::Black => tl!("Black"),
                OutputMode::Logo => tl!("Logo"),
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            files::plan_panel(ui, &state, &mut commands);
            if problems(ui, &state) {
                self.style_editor.open(StyleTarget::Default, &mut commands);
            }
            fonts::status(ui);
            Panels {
                state: &state,
                thumbnails: &mut self.thumbnails,
                library: &mut self.library,
                editing: &mut self.editing,
                files: &mut self.files,
                set_view: &mut self.set_view,
                commands: &mut commands,
            }
            .show(ui);
        });

        let mut keys = Vec::new();
        if self.output_open {
            let index = monitors::pick(self.prefs.output.monitor.as_ref(), state.output_settings.monitor, &monitors);
            let target = index.and_then(|i| monitors.get(i).map(|m| (i, m)));
            self.output_open = output::show_window(ui.ctx(), target, &mut self.output_frame, &mut self.shortcuts, &state, &mut keys);
        }
        self.shortcuts_dialog(ui.ctx());
        self.style_editor.ui(ui.ctx(), &state, &mut commands);
        // Last in the control window: the Escape and arrows the framework runtime took for it.
        keys.extend(self.shortcuts.window_commands(ui.ctx()));
        let sent = sent || !keys.is_empty();
        self.run_live(keys, &mut commands);

        // Rendering may have had to substitute a style's font; tell the engine so it is shown.
        commands.extend(fonts::substitution_commands());

        let changed = sent || !commands.is_empty();
        for command in commands {
            self.driver.send(command);
        }
        if changed {
            ui.ctx().request_repaint();
        }
    }

    /// Run the live keys: engine commands go to `commands`; F5 and Escape start and end the
    /// presentation, which on this branch shows and closes the output (spike, ADR-0009).
    fn run_live(&mut self, keys: Vec<shortcuts::Live>, commands: &mut Vec<Command>) {
        for key in keys {
            match key {
                shortcuts::Live::Engine(command) => commands.push(command),
                shortcuts::Live::StartPresentation => self.output_open = true,
                shortcuts::Live::EndPresentation => self.output_open = false,
            }
        }
    }

    /// The Keyboard Shortcuts list. Spike: it lists the live shortcuts and their keys; rebinding
    /// in a dialog waits for the full move to the framework (#35).
    fn shortcuts_dialog(&mut self, ctx: &egui::Context) {
        if !self.shortcuts_dialog {
            return;
        }
        let mut open = true;
        let keymap = self.shortcuts.keymap();
        egui::Window::new(tl!("Keyboard shortcuts")).open(&mut open).show(ctx, |ui| {
            egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
                for def in keymap.catalog() {
                    ui.label(&def.label);
                    let keys: Vec<String> = keymap.bindings(&def.command).iter().map(|b| b.to_string()).collect();
                    ui.label(keys.join(", "));
                    ui.end_row();
                }
            });
        });
        self.shortcuts_dialog = open;
    }

    /// Store the operator's shortcut changes with the other preferences.
    fn remember_shortcuts(&mut self) {
        self.prefs.shortcuts = self.shortcuts.overrides().clone();
        if let Some(save) = &mut self.save_prefs {
            save(&self.prefs);
        }
    }

    /// Replace the keys of one shortcut and remember the change, as the dialog does. Returns false
    /// when a key does not parse or the command is unknown.
    pub fn rebind(&mut self, command: &craft_keymap::CommandRef, keys: &[&str]) -> bool {
        let done = self.shortcuts.rebind(command, keys);
        if done {
            self.remember_shortcuts();
        }
        done
    }

    fn output_controls(&mut self, ui: &mut egui::Ui, monitors: &[MonitorInfo], initial: Option<usize>) {
        let current = monitors::pick(self.prefs.output.monitor.as_ref(), initial, monitors);
        if !monitors.is_empty() {
            let selected = current.map(|i| monitors[i].label(i)).unwrap_or_default();
            egui::ComboBox::from_label(tl!("Output monitor")).selected_text(selected).show_ui(ui, |ui| {
                for (i, monitor) in monitors.iter().enumerate() {
                    if ui.selectable_label(current == Some(i), monitor.label(i)).clicked() {
                        self.prefs.output.monitor = Some(MonitorChoice::of(monitor));
                        if let Some(save) = &mut self.save_prefs {
                            save(&self.prefs);
                        }
                        if self.output_open {
                            ui.ctx().send_viewport_cmd_to(output::viewport_id(), egui::ViewportCommand::SetMonitor(i));
                        }
                    }
                }
            });
        }
        let label = if self.output_open { tl!("Close output") } else { tl!("Show output") };
        if ui.button(label).clicked() {
            self.output_open = !self.output_open;
        }
    }
}

/// Blank and black as toggle buttons, with next and previous.
fn live_buttons(ui: &mut egui::Ui, state: &State, commands: &mut Vec<Command>) {
    if ui.button(tl!("Previous")).clicked() {
        commands.push(Command::PreviousSlide);
    }
    if ui.button(tl!("Next")).clicked() {
        commands.push(Command::NextSlide);
    }
    if ui.selectable_label(state.output.mode == OutputMode::Blank, tl!("Blank")).clicked() {
        commands.push(Command::ToggleBlank);
    }
    if ui.selectable_label(state.output.mode == OutputMode::Black, tl!("Black")).clicked() {
        commands.push(Command::ToggleBlack);
    }
    if ui.selectable_label(state.output.mode == OutputMode::Logo, tl!("Logo")).clicked() {
        commands.push(Command::ToggleLogo);
    }
    ui.separator();
    // Chords on each output (GLOSSARY "Chord line"); off until chosen.
    if ui.selectable_label(state.output.chords.window, tl!("Chords on output")).clicked() {
        commands.push(Command::ToggleChords(OutputId::Window));
    }
    if ui.selectable_label(state.output.chords.monitor, tl!("Chords on monitor")).clicked() {
        commands.push(Command::ToggleChords(OutputId::Monitor));
    }
    ui.separator();
    // The language mode of multilanguage sections (GLOSSARY "Language mode").
    let language = state.slide_options.language;
    let modes = [
        (LanguageMode::Both, tl!("Both languages")),
        (LanguageMode::Primary, tl!("Primary only")),
        (LanguageMode::Translation, tl!("Translation only")),
    ];
    let selected = modes.iter().find(|(m, _)| *m == language).map_or("", |(_, l)| l);
    egui::ComboBox::from_label(tl!("Language")).selected_text(selected).show_ui(ui, |ui| {
        for (mode, label) in modes {
            if ui.selectable_label(language == mode, label).clicked() && language != mode {
                commands.push(Command::SetLanguageMode(mode));
            }
        }
    });
}

/// The problems the operator should see. Returns true when the operator asked to fix a font in the
/// style editor.
fn problems(ui: &mut egui::Ui, state: &State) -> bool {
    let mut edit_style = false;
    for problem in &state.problems {
        match problem {
            Problem::SongUnreadable { id, error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not open the song “{id}”: {error}", id = id, error = error));
            }
            Problem::LibraryUnreadable { error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not read the library: {error}", error = error));
            }
            Problem::ArchiveUnimported { error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("The zip file could not be imported: {error}", error = error));
            }
            Problem::StylesUnreadable { error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not import the OpenSong styles: {error}", error = error));
            }
            Problem::SetUnreadable { id, error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not open the set “{id}”: {error}", id = id, error = error));
            }
            Problem::SettingsUnreadable { file, error } => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tl!("Could not import the OpenSong settings file {file}: {error}", file = file, error = error),
                );
            }
            Problem::SidecarUnreadable { id, error } => {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tl!("serviceFlow's own settings for the set “{id}”, so the defaults are used: {error}", id = id, error = error),
                );
            }
            Problem::SidecarUnsaved { id, error } => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tl!("Could not save serviceFlow's own settings for the set “{id}”: {error}", id = id, error = error),
                );
            }
            Problem::SongUnsaved { id, error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not save the song “{id}”: {error}", id = id, error = error));
            }
            Problem::TagsNotRenamed { id } => {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tl!("“{id}” was saved with its section tags as written: renaming them would have merged two sections.", id = id),
                );
            }
            Problem::SetUnsaved { id, error } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("Could not save the set “{id}”: {error}", id = id, error = error));
            }
            Problem::SetNameRefused { name, taken: true } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("A set called “{name}” already exists.", name = name));
            }
            Problem::SetNameRefused { name, taken: false } => {
                ui.colored_label(ui.visuals().error_fg_color, tl!("“{name}” cannot be used as a set name.", name = name));
            }
            Problem::PlanRefused(refusal) => {
                ui.colored_label(ui.visuals().error_fg_color, files::refusal_text(refusal));
            }
            Problem::PlanIncomplete { action, failure } => {
                ui.colored_label(ui.visuals().error_fg_color, files::failure_text(action, failure));
            }
            Problem::FontSubstituted { requested, used } => {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        tl!("Font not installed: “{requested}”, showing “{used}”. Line breaks may differ.", requested = requested, used = used),
                    );
                    if ui.button(tl!("Change the font in the style editor")).clicked() {
                        edit_style = true;
                    }
                });
            }
            Problem::DefaultStyleUnreadable { error } => {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tl!("serviceFlow's own default style could not be read, so OpenSong's is used: {error}", error = error),
                );
            }
            Problem::DefaultStyleUnsaved { error } => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tl!("Could not save serviceFlow's own default style (it applies until serviceFlow closes): {error}", error = error),
                );
            }
        }
    }
    edit_style
}

fn slides(
    ui: &mut egui::Ui,
    state: &State,
    thumbnails: &mut thumbnails::Thumbnails,
    editing: &mut bool,
    files: &mut files::FileActions,
    set_view: &mut set_panel::SetView,
    commands: &mut Vec<Command>,
) {
    // Operator notes of the selected set item sit under the grid, editable, and are never projected.
    let selected = state.set.as_ref().and_then(|set| Some((set.selected?, set.set.items.get(set.selected?)?)));
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
        if let Some((index, item)) = selected {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    set_view.field(ui, item, index, serviceflow_core::set_edit::ItemField::Notes, tl!("Notes"), true, commands);
                });
            });
        }
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| slide_grid(ui, state, thumbnails, editing, files, commands));
    });
}

fn slide_grid(
    ui: &mut egui::Ui,
    state: &State,
    thumbnails: &mut thumbnails::Thumbnails,
    editing: &mut bool,
    files: &mut files::FileActions,
    commands: &mut Vec<Command>,
) {
    let Some(open) = &state.song else {
        if state.set.as_ref().is_some_and(|set| set.selected.is_some()) && state.loading.is_none() {
            set_panel::placeholder(ui, state, commands);
        } else {
            ui.label(if state.loading.is_some() { tl!("Loading…") } else { tl!("No song is open.") });
        }
        return;
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&open.song.title).strong());
        // A custom or image item is edited in the Set panel, not in the song editor.
        if !open.id.is_set_item() && ui.button(tl!("Edit song")).clicked() {
            *editing = true;
        }
    });
    ui.horizontal_wrapped(|ui| files.song_buttons(ui, state, commands));
    key_bar::key_bar(ui, state, commands);
    if open.id.is_set_item() {
        set_panel::image_notice(ui, state, commands);
    }
    let points = egui::vec2(THUMBNAIL_WIDTH, THUMBNAIL_WIDTH * 9.0 / 16.0);
    let pixels = points * ui.ctx().pixels_per_point();
    let size = Size { width: pixels.x.round() as u32, height: pixels.y.round() as u32 };
    let live = state.open_live_index();
    let textures = thumbnails.for_song(ui.ctx(), state, size);
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let blank = textures.get(open.slides.len());
            for (index, (slide, texture)) in open.slides.iter().zip(textures).enumerate() {
                ui.vertical(|ui| {
                    let mut image = egui::Image::from_texture((texture.id(), points)).alt_text(slide.lines.join("\n")).sense(egui::Sense::click());
                    // Sections outside the presentation order: greyed, out of next/previous, but
                    // still clickable (ADR-0007).
                    let in_flow = open.is_in_flow(index);
                    if !in_flow {
                        image = image.tint(egui::Color32::from_gray(110));
                    }
                    let mut response = ui.add(image);
                    if !in_flow {
                        response = response.on_hover_text(tl!("Not in the presentation order"));
                    }
                    if live == Some(index) {
                        ui.painter().rect_stroke(
                            response.rect,
                            0.0,
                            egui::Stroke::new(3.0, ui.visuals().selection.bg_fill),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if response.clicked() {
                        commands.push(Command::GoLive { index });
                    }
                    // The label sits on the colour OpenSong gives this kind of section.
                    let color = match open.item_kind {
                        Some(kind) => state.slide_colors.color(kind),
                        None => state.slide_colors.for_tag(&slide.section),
                    };
                    match color {
                        Some(c) => {
                            egui::Frame::new().fill(egui::Color32::from_rgb(c.r, c.g, c.b)).inner_margin(2.0).show(ui, |ui| {
                                ui.set_width(THUMBNAIL_WIDTH - 4.0);
                                ui.label(egui::RichText::new(&slide.section).color(egui::Color32::BLACK));
                            });
                        }
                        None => {
                            ui.label(egui::RichText::new(&slide.section).weak());
                        }
                    }
                });
            }
            // The blank after the item: not part of the set, only of the presentation.
            if let Some(texture) = blank {
                ui.vertical(|ui| {
                    let image = egui::Image::from_texture((texture.id(), points)).alt_text(tl!("Blank")).sense(egui::Sense::click());
                    let response = ui.add(image).on_hover_text(tl!("Blank between this item and the next"));
                    if state.on_blank_after() {
                        ui.painter().rect_stroke(
                            response.rect,
                            0.0,
                            egui::Stroke::new(3.0, ui.visuals().selection.bg_fill),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if response.clicked() {
                        commands.push(Command::GoToItemBlank);
                    }
                    ui.label(egui::RichText::new(tl!("Blank")).weak());
                });
            }
        });
    });
}

impl<S: Storage + 'static> eframe::App for ControlWindow<S> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ControlWindow::ui(self, ui);
    }
}

/// The control window's frame decision. serviceFlow draws no title bar of its own, so it asks for the
/// system's (`TitleBarPref::System`); craft-window's default would turn decorations off.
#[cfg(not(target_arch = "wasm32"))]
pub fn control_frame() -> craft_window::policy::Decision {
    use craft_window::policy::{Backend, TitleBarPref, decide_for};
    decide_for(craft_window::Prefix::new("SERVICEFLOW"), Backend::from_env(), TitleBarPref::System)
}

/// The control window's native viewport, with the frame of [`control_frame`].
pub fn control_viewport() -> egui::ViewportBuilder {
    let builder =
        egui::ViewportBuilder::default().with_title(tl!("serviceFlow")).with_inner_size([1200.0, 800.0]).with_min_inner_size([640.0, 400.0]);
    #[cfg(not(target_arch = "wasm32"))]
    let builder = craft_window::policy::apply(builder, &control_frame().frame);
    builder
}
