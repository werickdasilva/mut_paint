use crate::core::input::PointerEvent;

/// Eventos de entrada vindos da GUI, já no formato do núcleo.
#[derive(Debug, Clone, Copy)]
pub enum AppEvents {
    PointerDown(PointerEvent),
    PointerMove(PointerEvent),
    PointerUp(PointerEvent),
    Scroll { delta_x: f64, delta_y: f64 },
}
