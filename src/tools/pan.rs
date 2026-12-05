use crate::core::canvas::Canvas;
use crate::core::command::Command;
use crate::core::event::AppEvents;
use crate::core::input::PointerEvent;
use crate::core::tool::{Tool, ToolContext};
use crate::geometry::Point;
use crate::program::ProgramState;

pub struct PanTool {
    last_point: Option<Point>,
}

impl PanTool {
    pub fn new() -> Self {
        PanTool { last_point: None }
    }
    pub fn on_event(&mut self, events: AppEvents, canvas: &mut Canvas, state: &mut ProgramState) {
        match events {
            AppEvents::MouseDown(point) => {
                self.last_point = Some(point);
                state.request_paint();
            }
            AppEvents::MouseMove(point) => {
                if let Some(last) = self.last_point {
                    let dx = point.x - last.x;
                    let dy = point.y - last.y;
                    canvas.position.x += dx;
                    canvas.position.y += dy;
                    self.last_point = Some(point);
                    state.request_paint();
                }
            }
            AppEvents::MouseUp(_) => {
                self.last_point = None;
                state.stop_request_paint();
            }
            _ => {}
        }
    }
}

impl Tool for PanTool {
    fn id(&self) -> &'static str {
        "builtin.pan"
    }

    fn on_press(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) {
        self.last_point = Some(ev.position);
        ctx.needs_paint = true;
    }

    fn on_move(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) {
        if let Some(last) = self.last_point {
            ctx.view.position.x += ev.position.x - last.x;
            ctx.view.position.y += ev.position.y - last.y;
            ctx.view.update_matrix();
            self.last_point = Some(ev.position);
            ctx.needs_paint = true;
        }
    }

    fn on_release(
        &mut self,
        _ctx: &mut ToolContext,
        _ev: &PointerEvent,
    ) -> Option<Box<dyn Command>> {
        self.last_point = None;
        None
    }
}
