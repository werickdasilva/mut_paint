use crate::geometry::Point;
use gtk::cairo::{Context, Matrix};

/// Estado visual do documento: zoom, pan e rotação.
///
/// Separado do `Document` — a janela pergunta à view como transformar
/// coordenadas e desenhar; o documento não sabe que ela existe.
pub struct ViewState {
    /// Posição do centro do documento na tela, em px.
    pub position: Point,
    /// Fator de zoom (1.0 = 100%).
    pub zoom: f64,
    /// Rotação em radianos.
    pub rotation: f64,
    /// Tamanho do conteúdo em px de documento (x = largura, y = altura).
    content_size: Point,
    /// Tamanho da área de desenho em px de tela. Atualizado a cada frame.
    viewport_size: Point,
    /// Última posição conhecida do ponteiro em coordenadas de tela.
    /// Útil como âncora para ações sem evento de ponteiro (botões de zoom).
    pub last_pointer: Point,
    /// Matriz documento → tela, recalculada por `update_matrix`.
    matrix: Matrix,
}

impl ViewState {
    pub fn new() -> Self {
        ViewState {
            position: Point::ZERO,
            zoom: 1.0,
            rotation: 0.0,
            content_size: Point::ZERO,
            viewport_size: Point::ZERO,
            last_pointer: Point::ZERO,
            matrix: Matrix::identity(),
        }
    }

    /// Define o tamanho do conteúdo (chamar ao abrir um documento)
    /// e recalcula a matriz.
    pub fn set_content_size(&mut self, width: f64, height: f64) {
        self.content_size = Point::new(width, height);
        self.update_matrix();
    }

    /// Recalcula a matriz a partir de `position`, `zoom`, `rotation` e
    /// `content_size`. Chamar depois de mudar qualquer um deles — assim
    /// `screen_to_canvas` funciona mesmo antes do primeiro frame.
    pub fn update_matrix(&mut self) {
        let mut m = Matrix::identity();
        m.translate(self.position.x, self.position.y);
        m.rotate(self.rotation);
        m.scale(self.zoom, self.zoom);
        m.translate(-self.content_size.x / 2.0, -self.content_size.y / 2.0);
        self.matrix = m;
    }

    /// Matriz atual (documento → tela).
    pub fn matrix(&self) -> Matrix {
        self.matrix
    }

    /// Converte uma coordenada de tela para coordenada do documento.
    pub fn screen_to_canvas(&self, screen_point: Point) -> Point {
        let mut m = self.matrix;
        m.invert();
        let (x, y) = m.transform_point(screen_point.x, screen_point.y);
        Point::new(x, y)
    }

    /// Aplica a transformação visual num contexto cairo.
    ///
    /// Repete as mesmas operações que geram `matrix`, para compor com o
    /// CTM que o contexto já tiver.
    pub fn apply_transform(&self, ctx: &Context) {
        ctx.translate(self.position.x, self.position.y);
        ctx.rotate(self.rotation);
        ctx.scale(self.zoom, self.zoom);
        ctx.translate(-self.content_size.x / 2.0, -self.content_size.y / 2.0);
    }

    /// Zoom com âncora: o ponto do documento sob `anchor` (coordenada de
    /// tela) permanece parado na tela. Funciona com rotação.
    /// Retorna true se o zoom mudou de fato.
    pub fn zoom_at(&mut self, anchor: Point, factor: f64) -> bool {
        let new_zoom = (self.zoom * factor).clamp(0.1, 10.0);
        if (new_zoom - self.zoom).abs() < f64::EPSILON {
            return false;
        }

        // ponto do documento que está sob o cursor
        let doc_point = self.screen_to_canvas(anchor);
        self.zoom = new_zoom;

        // posição tal que M_nova(doc_point) = anchor.
        // M(p) = position + R*S*(p - centro), então:
        // position = anchor - R*S*(doc_point - centro)
        let mut rs = Matrix::identity();
        rs.rotate(self.rotation);
        rs.scale(self.zoom, self.zoom);
        let (vx, vy) = rs.transform_point(
            doc_point.x - self.content_size.x / 2.0,
            doc_point.y - self.content_size.y / 2.0,
        );
        self.position = Point::new(anchor.x - vx, anchor.y - vy);
        self.update_matrix();
        true
    }

    /// Define o tamanho da área de desenho (chamado a cada frame).
    pub fn set_viewport_size(&mut self, width: f64, height: f64) {
        self.viewport_size = Point::new(width, height);
    }

    /// Zoom 100% (1:1 pixel a pixel), centralizado na viewport.
    /// Retorna true se o zoom mudou.
    pub fn zoom_actual(&mut self) -> bool {
        let anchor = Point::new(self.viewport_size.x / 2.0, self.viewport_size.y / 2.0);
        self.zoom_at(anchor, 1.0 / self.zoom)
    }

    /// Ajusta o zoom para o conteúdo inteiro caber na viewport,
    /// com `margin` px de respiro, e centraliza. Considera a rotação
    /// atual ao calcular a caixa envolvente.
    /// Retorna true se algo mudou.
    pub fn zoom_fit(&mut self, margin: f64) -> bool {
        let (vw, vh) = (self.viewport_size.x, self.viewport_size.y);
        let (cw, ch) = (self.content_size.x, self.content_size.y);
        if vw <= 0.0 || vh <= 0.0 || cw <= 0.0 || ch <= 0.0 {
            return false;
        }

        // Caixa envolvente do retângulo rotacionado.
        let (sin, cos) = self.rotation.sin_cos();
        let bw = cw * cos.abs() + ch * sin.abs();
        let bh = cw * sin.abs() + ch * cos.abs();

        let avail_w = (vw - 2.0 * margin).max(1.0);
        let avail_h = (vh - 2.0 * margin).max(1.0);
        let new_zoom = (avail_w / bw).min(avail_h / bh).clamp(0.1, 10.0);

        let changed = (new_zoom - self.zoom).abs() > f64::EPSILON
            || (self.position.x - vw / 2.0).abs() > f64::EPSILON
            || (self.position.y - vh / 2.0).abs() > f64::EPSILON;
        if !changed {
            return false;
        }

        self.zoom = new_zoom;
        self.position = Point::new(vw / 2.0, vh / 2.0);
        self.update_matrix();
        true
    }

    /// Zera a rotação da visão.
    pub fn reset_rotation(&mut self) {
        if self.rotation != 0.0 {
            self.rotation = 0.0;
            self.update_matrix();
        }
    }

    /// Rotaciona a visão em `radians` e recalcula a matriz.
    pub fn rotate_by(&mut self, radians: f64) {
        self.rotation += radians;
        self.update_matrix();
    }
}

impl Default for ViewState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::cairo::{Format, ImageSurface};

    fn assert_matrix_close(a: &Matrix, b: &Matrix) {
        for (x, y) in [
            (a.xx(), b.xx()),
            (a.yx(), b.yx()),
            (a.xy(), b.xy()),
            (a.yy(), b.yy()),
            (a.x0(), b.x0()),
            (a.y0(), b.y0()),
        ] {
            assert!((x - y).abs() < 1e-9, "{x} != {y}");
        }
    }

    #[test]
    fn matriz_confere_com_transformacao_do_contexto() {
        let mut view = ViewState::new();
        view.position = Point::new(30.0, -10.0);
        view.zoom = 2.5;
        view.rotation = 0.7;
        view.set_content_size(200.0, 100.0);
        view.update_matrix();

        let surface = ImageSurface::create(Format::ARgb32, 10, 10).unwrap();
        let ctx = Context::new(&surface).unwrap();
        view.apply_transform(&ctx);

        assert_matrix_close(&view.matrix(), &ctx.matrix());
    }

    #[test]
    fn screen_to_canvas_desenvolve_a_transformacao() {
        let mut view = ViewState::new();
        view.position = Point::new(50.0, 20.0);
        view.zoom = 1.5;
        view.rotation = 0.3;
        view.set_content_size(200.0, 100.0);

        let doc_point = Point::new(42.0, -17.0);
        let (sx, sy) = view.matrix().transform_point(doc_point.x, doc_point.y);
        let back = view.screen_to_canvas(Point::new(sx, sy));

        assert!((back.x - doc_point.x).abs() < 1e-9);
        assert!((back.y - doc_point.y).abs() < 1e-9);
    }

    #[test]
    fn zoom_at_mantem_o_ponto_sob_o_cursor_parado() {
        let mut view = ViewState::new();
        view.position = Point::new(50.0, 20.0);
        view.rotation = 0.4;
        view.set_content_size(200.0, 100.0);

        let anchor = Point::new(300.0, 150.0);
        let doc_point = view.screen_to_canvas(anchor);

        assert!(view.zoom_at(anchor, 1.5));
        let (sx, sy) = view.matrix().transform_point(doc_point.x, doc_point.y);

        assert!((sx - anchor.x).abs() < 1e-6);
        assert!((sy - anchor.y).abs() < 1e-6);
    }

    #[test]
    fn zoom_at_no_limite_nao_muda() {
        let mut view = ViewState::new();
        view.zoom = 10.0;
        view.set_content_size(100.0, 100.0);
        assert!(!view.zoom_at(Point::ZERO, 2.0));
    }
}
