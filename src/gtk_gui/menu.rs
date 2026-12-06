use crate::gtk_gui::{actions, floating, i18n::tr};
use gtk::{MenuButton, Orientation, gio, prelude::*};

/// Botão de menu flutuante (canto superior esquerdo) com dropdowns.
/// Substitui a barra de menustraditional — os itens apontam para as
/// mesmas ações `app.*` de antes.
pub fn build() -> gtk::Box {
    let file = gio::Menu::new();
    file.append(Some(tr("Novo documento")), Some(actions::app::NEW_DOCUMENT));
    file.append(Some(tr("Abrir imagem")), Some(actions::app::OPEN_IMAGE));
    file.append(Some(tr("Exportar PNG")), Some(actions::app::EXPORT_PNG));
    file.append(Some(tr("Sair")), Some(actions::app::EXIT));

    let edit = gio::Menu::new();
    edit.append(Some(tr("Desfazer")), Some(actions::app::UNDO));
    edit.append(Some(tr("Refazer")), Some(actions::app::REDO));

    let view = gio::Menu::new();
    view.append(Some(tr("Zoom 100%")), Some(actions::app::ZOOM_ACTUAL));
    view.append(Some(tr("Afastar")), Some(actions::app::ZOOM_OUT));
    view.append(Some(tr("Aproximar")), Some(actions::app::ZOOM_IN));
    view.append(Some(tr("Ajustar à janela")), Some(actions::app::ZOOM_FIT));
    view.append(Some(tr("Rotação 0°")), Some(actions::app::ROTATE_RESET));
    view.append(
        Some(tr("Girar para a esquerda")),
        Some(actions::app::ROTATE_LEFT),
    );
    view.append(
        Some(tr("Girar para a direita")),
        Some(actions::app::ROTATE_RIGHT),
    );
    view.append(
        Some(tr("Mostrar/ocultar interface")),
        Some(actions::app::TOGGLE_UI),
    );

    let root = gio::Menu::new();
    root.append_submenu(Some(tr("Arquivo")), &file);
    root.append_submenu(Some(tr("Editar")), &edit);
    root.append_submenu(Some(tr("Visualizar")), &view);

    let button = MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&root)
        .tooltip_text(tr("Menu"))
        .build();
    button.add_css_class("flat");
    button.add_css_class("tool");

    let panel = floating::panel(Orientation::Horizontal, 0);
    panel.append(&button);
    panel
}
