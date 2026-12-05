use crate::{
    core::{
        command::History,
        document::{DEFAULT_DPI, Document},
        error::CoreError,
        event::AppEvents,
        input::ScrollEvent,
        io, render,
        tool::{AppAction, Tool, ToolContext, ToolRegistry},
        view::ViewState,
    },
    program::ProgramState,
    tools::{BrushTool, PanTool, RotateTool, ZoomTool},
};
use gtk::{
    cairo::{Context, Format, ImageSurface},
    gdk::{RGBA, prelude::GdkCairoContextExt},
    gdk_pixbuf::Pixbuf,
};

pub struct App {
    document: Option<Document>,
    view: ViewState,
    tools: ToolRegistry,
    history: History,
}

impl App {
    pub fn new() -> Self {
        let mut tools = ToolRegistry::new();
        tools.register(Box::new(PanTool::new()));
        tools.register(Box::new(ZoomTool::new()));
        tools.register(Box::new(RotateTool::new()));
        tools.register(Box::new(BrushTool::new()));
        tools.set_active("builtin.pan");

        App {
            document: None,
            view: ViewState::new(),
            tools,
            history: History::new(),
        }
    }

    pub fn set_tool(&mut self, id: &str) {
        self.tools.set_active(id);
    }

    pub fn get_zoom(&self) -> f64 {
        self.view.zoom * 100.
    }

    pub fn get_rotate(&self) -> f64 {
        self.view.rotation.to_degrees()
    }

    /// Abre uma imagem como documento de uma camada.
    pub fn open_image(&mut self, pixbuf: Pixbuf) {
        let image = match ImageSurface::create(Format::ARgb32, pixbuf.width(), pixbuf.height()) {
            Ok(surface) => surface,
            Err(_) => return,
        };
        let ctx = Context::new(&image).unwrap();
        ctx.set_source_pixbuf(&pixbuf, 0., 0.);
        let _ = ctx.paint();

        if let Ok(doc) = Document::from_surface(image, DEFAULT_DPI) {
            self.view
                .set_content_size(doc.width as f64, doc.height as f64);
            self.document = Some(doc);
        }
    }

    /// Cria um documento novo. `background` preenche a camada base;
    /// `None` deixa transparente.
    pub fn new_document(&mut self, width: u32, height: u32, dpi: u32, background: Option<RGBA>) {
        if let Ok(mut doc) = Document::new_blank(width, height, dpi) {
            if let Some(color) = background {
                let surface = &doc.active_layer_mut().surface;
                let ctx = Context::new(surface).unwrap();
                ctx.set_source_rgba(
                    f64::from(color.red()),
                    f64::from(color.green()),
                    f64::from(color.blue()),
                    f64::from(color.alpha()),
                );
                let _ = ctx.paint();
            }
            self.view
                .set_content_size(doc.width as f64, doc.height as f64);
            self.document = Some(doc);
        }
    }

    /// Executa `f` sobre a ferramenta ativa com um `ToolContext` novo.
    /// Devolve se ela pediu repaint.
    fn with_active_tool<F>(&mut self, f: F) -> bool
    where
        F: FnOnce(&mut Box<dyn Tool>, &mut ToolContext),
    {
        let mut ctx = ToolContext {
            document: &mut self.document,
            view: &mut self.view,
            needs_paint: false,
        };
        let mut needs_paint = false;
        if let Some(tool) = self.tools.active_mut() {
            f(tool, &mut ctx);
            needs_paint = ctx.needs_paint;
        }
        needs_paint
    }

    /// Executa `f` sobre todas as ferramentas com um `ToolContext` novo
    /// compartilhado. Usado para scroll e ações de interface, que não
    /// dependem da ferramenta ativa. Devolve se pediu repaint.
    fn with_all_tools<F>(&mut self, f: F) -> bool
    where
        F: FnMut(&mut Box<dyn Tool>, &mut ToolContext),
    {
        let ids: Vec<_> = self.tools.ids().collect();
        let mut ctx = ToolContext {
            document: &mut self.document,
            view: &mut self.view,
            needs_paint: false,
        };
        let mut f = f;
        for id in ids {
            if let Some(tool) = self.tools.get_mut(id) {
                f(tool, &mut ctx);
            }
        }
        ctx.needs_paint
    }

    fn app_action(&mut self, action: AppAction) {
        self.with_all_tools(|tool, ctx| {
            let _ = tool.on_app_action(ctx, action);
        });
    }

    pub fn zoom_in(&mut self) {
        self.app_action(AppAction::ZoomIn);
    }

    pub fn zoom_out(&mut self) {
        self.app_action(AppAction::ZoomOut);
    }

    pub fn rotate_left(&mut self) {
        self.app_action(AppAction::RotateLeft);
    }

    pub fn rotate_right(&mut self) {
        self.app_action(AppAction::RotateRight);
    }

    pub fn on_event(&mut self, events: AppEvents, state: &mut ProgramState) {
        match events {
            AppEvents::PointerDown(ev) => {
                self.view.last_pointer = ev.position;
                if self.with_active_tool(|tool, ctx| tool.on_press(ctx, &ev)) {
                    state.request_paint();
                }
            }
            AppEvents::PointerMove(ev) => {
                self.view.last_pointer = ev.position;
                if self.with_active_tool(|tool, ctx| tool.on_move(ctx, &ev)) {
                    state.request_paint();
                }
            }
            AppEvents::PointerUp(ev) => {
                self.view.last_pointer = ev.position;
                let mut released = None;
                let needs_paint = self.with_active_tool(|tool, ctx| {
                    released = tool.on_release(ctx, &ev);
                });
                if let (Some(cmd), Some(doc)) = (released, self.document.as_mut()) {
                    self.history.execute(cmd, doc);
                }
                if needs_paint {
                    state.request_paint();
                }
            }
            AppEvents::Scroll { delta_x, delta_y } => {
                let scroll = ScrollEvent {
                    position: self.view.last_pointer,
                    delta_x,
                    delta_y,
                };
                if self.with_all_tools(|tool, ctx| tool.on_scroll(ctx, &scroll)) {
                    state.request_paint();
                }
            }
        }
    }

    /// Exporta o documento aberto como PNG. Erro se não houver documento.
    pub fn export_png(&self, path: &std::path::Path) -> Result<(), CoreError> {
        match &self.document {
            Some(doc) => io::png::export_png(doc, path),
            None => Err(CoreError::NoDocument),
        }
    }

    pub fn draw(&mut self, ctx: &Context) {
        if let Some(doc) = &self.document {
            render::render_document(ctx, doc, &self.view);
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
