use crate::gtk_gui::{actions, floating, i18n::tr};
use gtk::{Orientation, ToggleButton, glib::variant::ToVariant, prelude::*};

/// Ferramentas selecionáveis na paleta (zoom e rotação são ferramentas
/// de fundo — respondem a scroll/botões, não aparecem aqui).
const TOOLS: &[(&str, &str, &str)] = &[
    // (id no ToolRegistry, ícone, rótulo)
    ("builtin.pan", "tool-pan", "Mover"),
    ("builtin.brush", "tool-brush", "Pincel"),
];

/// Paleta de ferramentas: coluna vertical flutuante à esquerda.
///
/// Os botões usam a ação "app.toggle-action" com o id da ferramenta
/// como alvo — a ação com estado garante que só um fique ativo.
pub fn build() -> gtk::Box {
    let panel = floating::panel(Orientation::Vertical, 4);

    for (id, icon, label) in TOOLS {
        let button = ToggleButton::new();
        button.set_icon_name(icon);
        button.set_tooltip_text(Some(tr(label)));
        button.set_action_name(Some(actions::app::TOGGLE_ACTION));
        button.set_action_target_value(Some(&(*id).to_variant()));
        button.add_css_class("flat");
        button.add_css_class("tool");
        panel.append(&button);
    }

    panel
}
