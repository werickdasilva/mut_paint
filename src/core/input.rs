use crate::geometry::Point;
use std::time::Instant;

/// Evento de ponteiro normalizado (mouse, caneta, touch).
///
/// `position` está em coordenadas de tela (widget); a conversão para
/// coordenadas do documento é responsabilidade da ferramenta, via
/// `ViewState::screen_to_canvas`.
///
/// O formato já nasce com pressão e inclinação para não mudar quando o
/// suporte a tablet chegar (ver `docs/ARCHITECTURE.md`).
#[derive(Debug, Clone, Copy)]
pub struct PointerEvent {
    /// Posição em coordenadas de tela, em px.
    pub position: Point,
    /// Pressão normalizada de 0.0 a 1.0. Mouse sempre reporta 1.0.
    pub pressure: f64,
    /// Inclinação da caneta em graus (x = horizontal, y = vertical).
    /// Mouse e caneta sem reporte devolvem `Point::ZERO`.
    pub tilt: Point,
    /// Instante monotônico do evento.
    pub timestamp: Instant,
}

impl PointerEvent {
    /// Evento de mouse: pressão fixa em 1.0 e sem inclinação.
    pub fn mouse(x: f64, y: f64) -> Self {
        PointerEvent {
            position: Point::new(x, y),
            pressure: 1.0,
            tilt: Point::ZERO,
            timestamp: Instant::now(),
        }
    }
}

/// Evento de rolagem (roda do mouse ou touchpad).
#[derive(Debug, Clone, Copy)]
pub struct ScrollEvent {
    /// Posição em coordenadas de tela, em px.
    pub position: Point,
    pub delta_x: f64,
    pub delta_y: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_tem_pressao_cheia_e_sem_inclinacao() {
        let ev = PointerEvent::mouse(10.0, 20.0);
        assert_eq!(ev.position.x, 10.0);
        assert_eq!(ev.position.y, 20.0);
        assert_eq!(ev.pressure, 1.0);
        assert_eq!(ev.tilt.x, 0.0);
        assert_eq!(ev.tilt.y, 0.0);
    }
}
