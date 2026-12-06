use std::rc::Rc;

use crate::{
    gtk_gui::{actions, floating, i18n::tr},
    program::Program,
};
use gtk::{
    Align, Box, Button, Label, Orientation, Scale, Separator, Stack, StackTransitionType,
    prelude::*,
};

/// Ids das ferramentas no `ToolRegistry` — também são os nomes das
/// páginas no `Stack` de opções.
const TOOL_PAN: &str = "builtin.pan";
const TOOL_BRUSH: &str = "builtin.brush";

/// Barra de opções da ferramenta ativa: flutuante no topo.
/// Cada ferramenta tem uma página no `Stack`; a ação
/// "app.toggle-action" troca a página junto com a ferramenta.
/// `zoom`/`rotate` são labels atualizadas a cada repaint.
pub fn build(program: Rc<Program>, zoom: Rc<Label>, rotate: Rc<Label>) -> (Box, Stack) {
    let stack = Stack::new();
    stack.set_transition_type(StackTransitionType::Crossfade);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.set_interpolate_size(true);

    stack.add_named(&pan_page(zoom, rotate), Some(TOOL_PAN));
    stack.add_named(&brush_page(&program), Some(TOOL_BRUSH));
    stack.set_visible_child_name(TOOL_PAN);

    let panel = floating::panel(Orientation::Horizontal, 0);
    panel.append(&stack);
    (panel, stack)
}

// ---------- páginas ----------

fn pan_page(zoom: Rc<Label>, rotate: Rc<Label>) -> Box {
    let page = page();
    page.append(&Label::new(Some(tr("Arraste para mover a vista"))));
    page.append(zoom.as_ref());
    page.append(rotate.as_ref());
    page.append(&separator());
    for (label, action) in [
        ("100%", actions::app::ZOOM_ACTUAL),
        ("Ajustar à janela", actions::app::ZOOM_FIT),
        ("Rotação 0°", actions::app::ROTATE_RESET),
    ] {
        let b = Button::with_label(tr(label));
        b.set_action_name(Some(action));
        page.append(&b);
    }
    page
}

fn brush_page(program: &Rc<Program>) -> Box {
    let page = page();
    page.append(&slider(
        program.clone(),
        tr("Tamanho"),
        1.0,
        200.0,
        program.tool_option("size").unwrap_or(15.0),
        "size",
    ));
    page.append(&slider(
        program.clone(),
        tr("Opacidade"),
        0.0,
        100.0,
        program.tool_option("opacity").unwrap_or(1.0) * 100.0,
        "opacity",
    ));
    page
}

// ---------- helpers ----------

fn page() -> Box {
    let b = Box::new(Orientation::Horizontal, 10);
    b.set_valign(Align::Center);
    b
}

fn separator() -> Separator {
    Separator::new(Orientation::Vertical)
}

/// Slider ligado a uma opção numérica da ferramenta ativa
/// ("size" em px, "opacity" em %).
fn slider(
    program: Rc<Program>,
    label: &'static str,
    min: f64,
    max: f64,
    value: f64,
    key: &'static str,
) -> Box {
    let row = Box::new(Orientation::Horizontal, 6);
    row.append(&Label::new(Some(label)));
    let scale = Scale::with_range(Orientation::Horizontal, min, max, 1.0);
    scale.set_value(value);
    scale.set_draw_value(true);
    scale.set_value_pos(gtk::PositionType::Right);
    scale.connect_value_changed(move |s| {
        let v = s.value();
        // "opacity" é guardada como fração 0–1 na ferramenta.
        program.set_tool_option(key, if key == "opacity" { v / 100.0 } else { v });
    });
    row.append(&scale);
    row
}
