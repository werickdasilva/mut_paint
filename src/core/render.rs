use crate::core::{document::Document, view::ViewState};
use gtk::cairo::Context;

/// Compõe as camadas visíveis do documento na tela.
///
/// A GUI só chama esta função no draw — ela não sabe nada sobre
/// camadas. Opacidade é aplicada via alpha; modos de mesclagem e cache
/// de composição entram no M5.
pub fn render_document(ctx: &Context, doc: &Document, view: &ViewState) {
    ctx.save().unwrap();
    view.apply_transform(ctx);
    paint_layers(ctx, doc);
    ctx.restore().unwrap();
}

/// Estado vazio: texto centralizado orientando a criar ou abrir.
pub fn render_empty_state(ctx: &Context, width: f64, height: f64) {
    ctx.save().unwrap();
    ctx.select_font_face(
        "Sans",
        gtk::cairo::FontSlant::Normal,
        gtk::cairo::FontWeight::Normal,
    );
    ctx.set_font_size(16.0);
    let text = "Crie um documento (Ctrl+N) ou abra uma imagem (Ctrl+O)";
    if let Ok(ext) = ctx.text_extents(text) {
        let x = (width - ext.width()) / 2.0;
        let y = (height - ext.height()) / 2.0 - ext.y_bearing();
        ctx.move_to(x, y);
        let _ = ctx.show_text(text);
    }
    ctx.restore().unwrap();
}

/// Pinta as camadas visíveis do documento em `ctx`, sem transformação.
/// Usado tanto pela tela quanto pela exportação.
pub fn paint_layers(ctx: &Context, doc: &Document) {
    for layer in &doc.layers {
        if !layer.visible {
            continue;
        }
        ctx.set_source_surface(&layer.surface, 0., 0.).unwrap();
        ctx.paint_with_alpha(layer.opacity).unwrap();
    }
}
