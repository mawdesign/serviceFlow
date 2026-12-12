//! Hosting the Craft framework runtime (ADR-0008; spike #33).
//!
//! serviceFlow keeps its own eframe `App`, so it calls the runtime's `embed` hooks itself, as
//! `craft-libs/docs/craft-framework.md` 2.2 lays out: [`Hosted::install`] once when the app is
//! created, then `before_input` (eframe's `raw_input_hook`), `logic` and, each pass, `before_ui`.
//!
//! What the runtime takes over for the whole window is listed in that section. For the live keys
//! it matters that, with nothing focused, it takes Escape and the arrows for the window; they reach
//! serviceFlow through `Shortcuts::window_commands`.
//!
//! The app's fonts stay egui's defaults: the runtime is installed without the framework's font
//! stack (`craft_ui::install`, not `embed::install`).

use std::sync::Arc;

use craft_host::target::ShellInfo;
use craft_ui::InstallSpec;
use craft_ui::runtime::env::RootEnv;
use craft_ui::runtime::frame::FrameInput;
use craft_ui::shell::embed::{self, CloseDecision};

/// An eframe app with the framework runtime installed on its context.
pub struct Hosted<A> {
    inner: A,
}

impl<A> Hosted<A> {
    /// Install the runtime on `ctx` with `spec` and host `inner` on it. Call it once, before the
    /// first frame (eframe's `CreationContext`).
    pub fn install(ctx: &egui::Context, spec: InstallSpec, inner: A) -> Result<Self, craft_ui::InstallError> {
        craft_ui::install(ctx, spec)?;
        Ok(Self { inner })
    }

    pub fn inner(&self) -> &A {
        &self.inner
    }

    pub fn inner_mut(&mut self) -> &mut A {
        &mut self.inner
    }
}

/// The install for the desktop: the running platform's services and the control window's frame
/// decision (the system's title bar).
#[cfg(not(target_arch = "wasm32"))]
pub fn desktop_spec() -> InstallSpec {
    let mut spec = InstallSpec::new(ShellInfo::current(), Arc::new(craft_window::system::SystemWindows));
    spec.frame = Some(crate::control_frame());
    spec.app_id = "serviceflow".to_owned();
    spec
}

/// An install with no window system services, for tests and machines without a display.
pub fn headless_spec() -> InstallSpec {
    InstallSpec::new(ShellInfo::current(), Arc::new(craft_window::system::NoWindows))
}

impl<A: eframe::App> eframe::App for Hosted<A> {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.inner.raw_input_hook(ctx, raw_input);
        // serviceFlow gives the runtime no commands of its own yet: its keys stay its own (spike).
        embed::before_input(ctx, |_output| FrameInput::new(RootEnv::default()));
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.inner.logic(ctx, frame);
        // The control window closes as it did before the runtime: nothing to ask about yet.
        embed::logic(ctx, || CloseDecision::Close);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        embed::before_ui(ui.ctx(), frame);
        self.inner.ui(ui, frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.inner.save(storage);
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.inner.on_exit(gl);
    }
}
