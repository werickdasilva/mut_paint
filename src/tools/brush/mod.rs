pub(crate) mod brush_definition;
mod brush_manager;

use crate::{
    core::{
        command::Command,
        input::PointerEvent,
        tool::{Tool, ToolContext},
    },
    geometry::Point,
};
use brush_manager::BrushManager;
use gtk::cairo::Context;
use rand::Rng;

pub struct BrushTool {
    brush_manager: BrushManager,
    is_drawing: bool,
    last_point: Point,
    thickness: f64,
    spacing: f64,
    /// Opacidade do traço de 0.0 a 1.0.
    opacity: f64,
}

impl BrushTool {
    pub fn new() -> Self {
        let mut brush_manager = BrushManager::new();
        brush_manager.load_default().unwrap();

        BrushTool {
            brush_manager,
            is_drawing: false,
            last_point: Point::ZERO,
            thickness: 15.0,
            spacing: 0.1,
            opacity: 1.0,
        }
    }

    fn draw_stamp(&mut self, ctx: &Context, image_point: Point) {
        let mut rng = rand::rng();
        let angle_step = 15;
        let n_steps = 360 / angle_step;
        let angle_index = rng.random_range(0..n_steps);
        let angle_deg = angle_index * angle_step;

        if let Some(brush) = self.brush_manager.get_active_brush_mut() {
            let cached = brush.get_cached(self.thickness, angle_deg);

            ctx.save().unwrap();
            let x = image_point.x - (cached.width() as f64) / 2.0;
            let y = image_point.y - (cached.height() as f64) / 2.0;
            ctx.set_source_surface(cached, x, y).unwrap();
            ctx.paint_with_alpha(self.opacity).unwrap();
            ctx.restore().unwrap();
        }
    }

    fn draw_stamps(&mut self, ctx: &Context, start: Point, end: Point) {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let distance = dx.hypot(dy);

        const CONTINUOUS_SPACING_FACTOR: f64 = 0.7;
        let ideal_continuous_spacing = self.thickness * CONTINUOUS_SPACING_FACTOR;
        let spacing_use = self.spacing.min(ideal_continuous_spacing).max(1.0);
        let steps = (distance / spacing_use).ceil() as u32;

        if steps == 0 {
            self.draw_stamp(ctx, end);
            return;
        }

        for i in 0..=steps {
            let t = (i as f64) / (steps as f64);
            let p = Point {
                x: start.x + dx * t,
                y: start.y + dy * t,
            };
            self.draw_stamp(ctx, p);
        }
    }
}

impl Tool for BrushTool {
    fn id(&self) -> &'static str {
        "builtin.brush"
    }

    fn on_press(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) {
        let Some(doc) = ctx.document.as_mut() else {
            return;
        };
        let layer = doc.active_layer_mut();
        if layer.locked {
            return;
        }
        let Ok(cctx) = Context::new(layer.surface.clone()) else {
            return;
        };

        let image_point = ctx.view.screen_to_canvas(ev.position);
        self.last_point = image_point;
        self.is_drawing = true;
        self.draw_stamp(&cctx, image_point);
        ctx.needs_paint = true;
        ctx.document_dirty = true;
    }

    fn on_move(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) {
        if !self.is_drawing {
            return;
        }
        let Some(doc) = ctx.document.as_mut() else {
            return;
        };
        let layer = doc.active_layer_mut();
        if layer.locked {
            return;
        }
        let Ok(cctx) = Context::new(layer.surface.clone()) else {
            return;
        };

        let image_point = ctx.view.screen_to_canvas(ev.position);
        self.draw_stamps(&cctx, self.last_point, image_point);
        self.last_point = image_point;
        ctx.needs_paint = true;
        ctx.document_dirty = true;
    }

    fn on_release(
        &mut self,
        _ctx: &mut ToolContext,
        _ev: &PointerEvent,
    ) -> Option<Box<dyn Command>> {
        self.is_drawing = false;
        None
    }

    fn get_option(&self, key: &str) -> Option<f64> {
        match key {
            "size" => Some(self.thickness),
            "opacity" => Some(self.opacity),
            _ => None,
        }
    }

    fn set_option(&mut self, key: &str, value: f64) -> bool {
        match key {
            "size" => {
                self.thickness = value.clamp(1.0, 500.0);
                true
            }
            "opacity" => {
                self.opacity = value.clamp(0.0, 1.0);
                true
            }
            _ => false,
        }
    }
}
