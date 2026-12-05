use crate::core::canvas::Canvas;
use crate::core::command::Command;
use crate::core::event::AppEvents;
use crate::core::input::{PointerEvent, ScrollEvent};
use crate::core::tool::{AppAction, Tool, ToolContext};
use crate::geometry::Point;
use crate::program::ProgramState;

const ZOOM_IN_FACTOR: f64 = 1.1;
const ZOOM_OUT_FACTOR: f64 = 1.0 / 1.1;

pub struct ZoomTool {
    point: Point,
}

impl ZoomTool {
    pub fn new() -> Self {
        ZoomTool { point: Point::ZERO }
    }

    pub fn zoom_in(&mut self, canvas: &mut Canvas) {
        self.apply_zoom(-1.0, canvas); // delta_y negativo => zoom in
    }

    pub fn zoom_out(&mut self, canvas: &mut Canvas) {
        self.apply_zoom(1.0, canvas); // delta_y positivo => zoom out
    }

    fn apply_zoom(&mut self, delta_y: f64, canvas: &mut Canvas) {
        let zoom_factor = if delta_y < 0.0 { 1.1 } else { 1.0 / 1.1 };

        let pre_zoom_x = (self.point.x - canvas.position.x) / canvas.zoom;
        let pre_zoom_y = (self.point.y - canvas.position.y) / canvas.zoom;

        let new_zoom = (canvas.zoom * zoom_factor).clamp(0.1, 10.0);
        if (new_zoom - canvas.zoom).abs() > f64::EPSILON {
            canvas.zoom = new_zoom;
            canvas.position.x = self.point.x - (pre_zoom_x * new_zoom);
            canvas.position.y = self.point.y - (pre_zoom_y * new_zoom);
        }
    }

    pub fn on_event(&mut self, events: AppEvents, canvas: &mut Canvas, state: &mut ProgramState) {
        match events {
            AppEvents::MouseMove(point) => self.point = point,
            AppEvents::ScrollEvent { delta_y } => {
                let zoom_factor = if delta_y < 0.0 { 1.1 } else { 1.0 / 1.1 };
                let pre_zoom_x = (self.point.x - canvas.position.x) / canvas.zoom;
                let pre_zoom_y = (self.point.y - canvas.position.y) / canvas.zoom;

                let new_zoom = (canvas.zoom * zoom_factor).clamp(0.1, 10.0);
                if new_zoom != canvas.zoom {
                    canvas.zoom = new_zoom;
                    canvas.position.x = self.point.x - (pre_zoom_x * new_zoom);
                    canvas.position.y = self.point.y - (pre_zoom_y * new_zoom);
                    state.request_paint();
                }
            }
            _ => {}
        }
    }
}

impl Tool for ZoomTool {
    fn id(&self) -> &'static str {
        "builtin.zoom"
    }

    fn on_press(&mut self, _ctx: &mut ToolContext, ev: &PointerEvent) {
        self.point = ev.position;
    }

    fn on_move(&mut self, _ctx: &mut ToolContext, ev: &PointerEvent) {
        self.point = ev.position;
    }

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
        let factor = match action {
            AppAction::ZoomIn => ZOOM_IN_FACTOR,
            AppAction::ZoomOut => ZOOM_OUT_FACTOR,
            _ => return false,
        };
        if ctx.view.zoom_at(self.point, factor) {
            ctx.needs_paint = true;
        }
        true
    }
}
