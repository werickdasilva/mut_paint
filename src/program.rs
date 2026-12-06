use crate::core::{
    app::{App, LayerInfo},
    document::BlendMode,
    event::AppEvents,
};
use gtk::{cairo::Context, gdk::RGBA, gdk_pixbuf::Pixbuf};
use std::cell::RefCell;

#[derive(Default)]
pub struct ProgramState {
    needs_paint: bool,
}

impl ProgramState {
    pub fn request_paint(&mut self) {
        self.needs_paint = true;
    }

    pub fn stop_request_paint(&mut self) {
        self.needs_paint = false;
    }

    pub fn needs_paint(&self) -> bool {
        self.needs_paint
    }
}

pub struct Program {
    app: RefCell<App>,
    pub state: RefCell<ProgramState>,
}

impl Program {
    pub fn new() -> Self {
        Program {
            app: RefCell::new(App::new()),
            state: RefCell::default(),
        }
    }

    pub fn set_tool(&self, id: &str) {
        self.app.borrow_mut().set_tool(id);
    }

    pub fn zoom_in(&self) {
        self.app.borrow_mut().zoom_in();
    }

    pub fn zoom_out(&self) {
        self.app.borrow_mut().zoom_out();
    }

    pub fn zoom_actual(&self) {
        self.app.borrow_mut().zoom_actual();
    }

    pub fn zoom_fit(&self) {
        self.app.borrow_mut().zoom_fit();
    }

    pub fn rotate_reset(&self) {
        self.app.borrow_mut().rotate_reset();
    }

    pub fn rotate_left(&self) {
        self.app.borrow_mut().rotate_left();
    }

    pub fn rotate_right(&self) {
        self.app.borrow_mut().rotate_right();
    }

    pub fn zoom_view(&self) -> String {
        let zoom = self.app.borrow().get_zoom();
        format!("{:.1}%", zoom)
    }

    pub fn rotate_view(&self) -> String {
        let rotate = self.app.borrow().get_rotate();
        format!("{:.1}°", rotate)
    }
    pub fn open_image(&self, path: &std::path::Path) -> Result<(), String> {
        match Pixbuf::from_file(path) {
            Ok(pixbuf) => {
                self.app.borrow_mut().open_image(pixbuf, Some(path));
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn new_document(&self, width: u32, height: u32, dpi: u32, background: Option<RGBA>) {
        self.app
            .borrow_mut()
            .new_document(width, height, dpi, background);
        self.state.borrow_mut().request_paint();
    }

    pub fn export_png(&self, path: &std::path::Path) -> Result<(), String> {
        self.app
            .borrow_mut()
            .export_png(path)
            .map_err(|e| e.to_string())
    }

    /// Título da janela com nome do arquivo e marca de não salvo.
    pub fn title(&self) -> String {
        self.app.borrow().title()
    }

    /// `true` quando há alterações não salvas no documento.
    pub fn is_dirty(&self) -> bool {
        self.app.borrow().is_dirty()
    }

    // ---------- opções da ferramenta ativa ----------

    pub fn tool_option(&self, key: &str) -> Option<f64> {
        self.app.borrow().tool_option(key)
    }

    pub fn set_tool_option(&self, key: &str, value: f64) -> bool {
        self.app.borrow_mut().set_tool_option(key, value)
    }

    // ---------- camadas ----------

    pub fn layers(&self) -> Vec<LayerInfo> {
        self.app.borrow().layers_info()
    }

    pub fn set_layer_visible(&self, index: usize, visible: bool) {
        self.app.borrow_mut().set_layer_visible(index, visible);
        self.state.borrow_mut().request_paint();
    }

    pub fn set_layer_opacity(&self, index: usize, opacity: f64) {
        self.app.borrow_mut().set_layer_opacity(index, opacity);
        self.state.borrow_mut().request_paint();
    }

    pub fn set_layer_blend(&self, index: usize, blend: BlendMode) {
        self.app.borrow_mut().set_layer_blend(index, blend);
        self.state.borrow_mut().request_paint();
    }

    pub fn select_layer(&self, index: usize) {
        self.app.borrow_mut().select_layer(index);
    }

    pub fn add_layer(&self) {
        if self.app.borrow_mut().add_layer() {
            self.state.borrow_mut().request_paint();
        }
    }

    // ---------- histórico ----------

    pub fn undo(&self) {
        if self.app.borrow_mut().undo().is_some() {
            self.state.borrow_mut().request_paint();
        }
    }

    pub fn redo(&self) {
        if self.app.borrow_mut().redo().is_some() {
            self.state.borrow_mut().request_paint();
        }
    }

    pub fn on_event(&self, events: AppEvents) {
        self.app
            .borrow_mut()
            .on_event(events, &mut self.state.borrow_mut());
    }

    pub fn draw(&self, ctx: &Context, width: f64, height: f64) {
        self.app.borrow_mut().draw(ctx, width, height);
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}
