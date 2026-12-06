use crate::gtk_gui::{actions, floating, i18n::tr};
use gtk::{Button, Orientation, prelude::*};

/// Barra de histórico: desfazer/refazer, flutuante no canto inferior
/// esquerdo. Os comandos passam a existir de verdade no M4.
pub fn build() -> gtk::Box {
    let panel = floating::panel(Orientation::Horizontal, 4);

    for (icon, action, tip) in [
        (
            "edit-undo-symbolic",
            actions::app::UNDO,
            "Desfazer (Ctrl+Z)",
        ),
        (
            "edit-redo-symbolic",
            actions::app::REDO,
            "Refazer (Ctrl+Shift+Z)",
        ),
    ] {
        let b = Button::from_icon_name(icon);
        b.set_action_name(Some(action));
        b.set_tooltip_text(Some(tr(tip)));
        b.add_css_class("flat");
        b.add_css_class("tool");
        panel.append(&b);
    }

    panel
}
