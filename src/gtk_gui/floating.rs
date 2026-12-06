use gtk::prelude::*;

/// Cria um painel flutuante (caixa com o estilo `.floating-panel`).
pub fn panel(orientation: gtk::Orientation, spacing: i32) -> gtk::Box {
    let b = gtk::Box::new(orientation, spacing);
    b.add_css_class("floating-panel");
    b
}

/// Posiciona um widget por cima do canvas, com margem fixa.
/// Fora da área do widget, os eventos continuam indo para o canvas.
pub fn place(
    overlay: &gtk::Overlay,
    widget: &impl IsA<gtk::Widget>,
    halign: gtk::Align,
    valign: gtk::Align,
) {
    const MARGIN: i32 = 12;
    widget.set_halign(halign);
    widget.set_valign(valign);
    widget.set_margin_top(MARGIN);
    widget.set_margin_bottom(MARGIN);
    widget.set_margin_start(MARGIN);
    widget.set_margin_end(MARGIN);
    overlay.add_overlay(widget);
}
