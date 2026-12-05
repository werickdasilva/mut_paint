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
