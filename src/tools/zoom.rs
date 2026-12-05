use crate::core::command::Command;
use crate::core::input::{PointerEvent, ScrollEvent};
use crate::core::tool::{AppAction, Tool, ToolContext};

const ZOOM_IN_FACTOR: f64 = 1.1;
const ZOOM_OUT_FACTOR: f64 = 1.0 / 1.1;
/// Respiro em px deixado ao redor do conteúdo no "ajustar à janela".
const ZOOM_FIT_MARGIN: f64 = 40.0;

/// Zoom é uma ferramenta "de fundo": não é selecionável na toolbar, mas
/// responde a scroll e às ações de interface em qualquer ferramenta ativa.
pub struct ZoomTool;

impl ZoomTool {
    pub fn new() -> Self {
        ZoomTool
    }
}

impl Tool for ZoomTool {
    fn id(&self) -> &'static str {
        "builtin.zoom"
    }

    fn on_press(&mut self, _ctx: &mut ToolContext, _ev: &PointerEvent) {}

    fn on_move(&mut self, _ctx: &mut ToolContext, _ev: &PointerEvent) {}

    fn on_release(
        &mut self,
        _ctx: &mut ToolContext,
        _ev: &PointerEvent,
    ) -> Option<Box<dyn Command>> {
        None
    }

    fn on_scroll(&mut self, ctx: &mut ToolContext, ev: &ScrollEvent) {
        let factor = if ev.delta_y < 0.0 {
            ZOOM_IN_FACTOR
        } else {
            ZOOM_OUT_FACTOR
        };
        if ctx.view.zoom_at(ev.position, factor) {
            ctx.needs_paint = true;
        }
    }

    fn on_app_action(&mut self, ctx: &mut ToolContext, action: AppAction) -> bool {
        let changed = match action {
            AppAction::ZoomIn => ctx.view.zoom_at(ctx.view.last_pointer, ZOOM_IN_FACTOR),
            AppAction::ZoomOut => ctx.view.zoom_at(ctx.view.last_pointer, ZOOM_OUT_FACTOR),
            AppAction::ZoomActual => ctx.view.zoom_actual(),
            AppAction::ZoomFit => ctx.view.zoom_fit(ZOOM_FIT_MARGIN),
            _ => return false,
        };
        if changed {
            ctx.needs_paint = true;
        }
        true
    }
}
