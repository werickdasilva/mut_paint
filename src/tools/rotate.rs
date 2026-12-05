use crate::core::canvas::Canvas;
use crate::core::command::Command;
use crate::core::input::PointerEvent;
use crate::core::tool::{AppAction, Tool, ToolContext};
use std::f64;

pub struct RotateTool {
    step: f64,
}

impl RotateTool {
    pub fn new() -> Self {
        Self {
            step: f64::consts::PI / 36.0, //5 degrees
        }
    }

    pub fn rotate_left(&self, canvas: &mut Canvas) {
        canvas.rotation -= self.step
    }
    pub fn rotate_right(&self, canvas: &mut Canvas) {
        canvas.rotation += self.step
    }
}

impl Tool for RotateTool {
    fn id(&self) -> &'static str {
        "builtin.rotate"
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

    fn on_app_action(&mut self, ctx: &mut ToolContext, action: AppAction) -> bool {
        match action {
            AppAction::RotateLeft => ctx.view.rotate_by(-self.step),
            AppAction::RotateRight => ctx.view.rotate_by(self.step),
            _ => return false,
        }
        ctx.needs_paint = true;
        true
    }
}
