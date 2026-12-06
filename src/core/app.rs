use crate::{
    core::{
        command::History,
        document::{BlendMode, DEFAULT_DPI, Document},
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

/// Informações de uma camada para a UI (painel de camadas).
pub struct LayerInfo {
    pub name: String,
    pub visible: bool,
    pub opacity: f64,
    pub locked: bool,
    pub blend: BlendMode,
    /// `true` na camada que recebe os traços.
    pub active: bool,
}

pub struct App {
    document: Option<Document>,
    view: ViewState,
    tools: ToolRegistry,
    history: History,
    /// Caminho do arquivo de origem; `None` para documento novo.
    file_path: Option<std::path::PathBuf>,
    /// `true` quando o documento tem alterações não salvas.
    dirty: bool,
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
            file_path: None,
            dirty: false,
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
    /// `path` é guardado para o título da janela.
    pub fn open_image(&mut self, pixbuf: Pixbuf, path: Option<&std::path::Path>) {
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
            self.file_path = path.map(|p| p.to_path_buf());
            self.dirty = false;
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
            self.file_path = None;
            self.dirty = false;
        }
    }

    /// `true` quando o documento tem alterações não salvas.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Título da janela: "MutPaint — nome_do_arquivo" com " *" quando
    /// há alterações não salvas. Documento sem arquivo vira "Sem título".
    pub fn title(&self) -> String {
        let name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Sem título".to_string());
        if self.dirty {
            format!("MutPaint — {name} *")
        } else {
            format!("MutPaint — {name}")
        }
    }

    // ---------- opções da ferramenta ativa ----------

    /// Lê uma opção numérica ("size", "opacity") da ferramenta ativa.
    pub fn tool_option(&self, key: &str) -> Option<f64> {
        let id = self.tools.active_id()?;
        self.tools.get(id)?.get_option(key)
    }

    /// Define uma opção numérica na ferramenta ativa.
    /// Retorna `false` se a ferramenta não reconheceu a chave.
    pub fn set_tool_option(&mut self, key: &str, value: f64) -> bool {
        self.tools
            .active_mut()
            .map(|t| t.set_option(key, value))
            .unwrap_or(false)
    }

    // ---------- camadas ----------

    /// Lista as camadas do documento para a UI. Vazio sem documento.
    pub fn layers_info(&self) -> Vec<LayerInfo> {
        match &self.document {
            Some(doc) => doc
                .layers
                .iter()
                .enumerate()
                .map(|(i, l)| LayerInfo {
                    name: l.name.clone(),
                    visible: l.visible,
                    opacity: l.opacity,
                    locked: l.locked,
                    blend: l.blend,
                    active: i == doc.active_layer,
                })
                .collect(),
            None => Vec::new(),
        }
    }

    /// Mostra/esconde a camada `index`.
    pub fn set_layer_visible(&mut self, index: usize, visible: bool) {
        if let Some(doc) = &mut self.document
            && let Some(layer) = doc.layers.get_mut(index)
        {
            layer.visible = visible;
        }
    }

    /// Opacidade (0.0–1.0) da camada `index`.
    pub fn set_layer_opacity(&mut self, index: usize, opacity: f64) {
        if let Some(doc) = &mut self.document
            && let Some(layer) = doc.layers.get_mut(index)
        {
            layer.opacity = opacity.clamp(0.0, 1.0);
        }
    }

    /// Modo de mesclagem da camada `index`.
    pub fn set_layer_blend(&mut self, index: usize, blend: BlendMode) {
        if let Some(doc) = &mut self.document
            && let Some(layer) = doc.layers.get_mut(index)
        {
            layer.blend = blend;
        }
    }

    /// Torna a camada `index` a ativa (destino dos traços).
    pub fn select_layer(&mut self, index: usize) {
        if let Some(doc) = &mut self.document
            && index < doc.layers.len()
        {
            doc.active_layer = index;
        }
    }

    /// Adiciona uma camada acima da ativa. Retorna false sem documento
    /// ou se a criação da surface falhar.
    pub fn add_layer(&mut self) -> bool {
        let Some(doc) = &mut self.document else {
            return false;
        };
        let name = format!("Camada {}", doc.layers.len() + 1);
        match doc.add_layer(name) {
            Ok(_) => {
                self.dirty = true;
                true
            }
            Err(_) => false,
        }
    }

    // ---------- histórico ----------

    /// Desfaz a última ação. Retorna o nome do comando desfeito.
    pub fn undo(&mut self) -> Option<String> {
        let doc = self.document.as_mut()?;
        let name = self.history.undo(doc)?;
        self.dirty = true;
        Some(name)
    }

    /// Refaz a última ação desfeita.
    pub fn redo(&mut self) -> Option<String> {
        let doc = self.document.as_mut()?;
        let name = self.history.redo(doc)?;
        self.dirty = true;
        Some(name)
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
            document_dirty: false,
        };
        let mut needs_paint = false;
        if let Some(tool) = self.tools.active_mut() {
            f(tool, &mut ctx);
            needs_paint = ctx.needs_paint;
            self.dirty |= ctx.document_dirty;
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
            document_dirty: false,
        };
        let mut f = f;
        for id in ids {
            if let Some(tool) = self.tools.get_mut(id) {
                f(tool, &mut ctx);
            }
        }
        self.dirty |= ctx.document_dirty;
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

    /// Zoom 100%, centralizado na área de desenho.
    pub fn zoom_actual(&mut self) {
        self.app_action(AppAction::ZoomActual);
    }

    /// Ajusta o conteúdo inteiro à área de desenho.
    pub fn zoom_fit(&mut self) {
        self.app_action(AppAction::ZoomFit);
    }

    /// Volta a rotação para 0°.
    pub fn rotate_reset(&mut self) {
        self.app_action(AppAction::RotateReset);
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

    /// Exporta o documento aberto como PNG. Em caso de sucesso, o
    /// arquivo passa a ser o "documento salvo" (limpa o `*`).
    pub fn export_png(&mut self, path: &std::path::Path) -> Result<(), CoreError> {
        match &self.document {
            Some(doc) => io::png::export_png(doc, path)?,
            None => return Err(CoreError::NoDocument),
        }
        self.file_path = Some(path.to_path_buf());
        self.dirty = false;
        Ok(())
    }

    pub fn draw(&mut self, ctx: &Context, width: f64, height: f64) {
        self.view.set_viewport_size(width, height);
        match &self.document {
            Some(doc) => render::render_document(ctx, doc, &self.view),
            // Estado vazio: orienta o usuário sobre como começar.
            None => render::render_empty_state(ctx, width, height),
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
