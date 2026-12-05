use crate::core::{app::App, event::AppEvents};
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
