use crate::gtk_gui::{actions, i18n::tr};
use gtk::{
    Application,
    gio::{Menu, MenuItem},
    prelude::GtkApplicationExt,
};

pub struct MenuBar {}

impl MenuBar {
    pub fn install(app: &Application) {
        let menu_bar = Menu::new();

        menu_bar.append_submenu(Some(tr("Arquivo")), &Self::menu_file());
        menu_bar.append_submenu(Some(tr("Visualizar")), &Self::menu_view());

        app.set_menubar(Some(&menu_bar));
    }

    fn menu_file() -> Menu {
        let file = Menu::new();
        let new_document =
            MenuItem::new(Some(tr("Novo documento")), Some(actions::app::NEW_DOCUMENT));
        let export_png = MenuItem::new(Some(tr("Exportar PNG")), Some(actions::app::EXPORT_PNG));
        let open_file = MenuItem::new(Some(tr("Abrir imagem")), Some(actions::app::OPEN_IMAGE));
        let exit = MenuItem::new(Some(tr("Sair")), Some(actions::app::EXIT));

        file.append_item(&new_document);
        file.append_item(&open_file);
        file.append_item(&export_png);
        file.append_item(&exit);

        file
    }

    fn menu_view() -> Menu {
        let view = Menu::new();
        let zoom_actual = MenuItem::new(Some(tr("Zoom 100%")), Some(actions::app::ZOOM_ACTUAL));
        let zoom_fit = MenuItem::new(Some(tr("Ajustar à janela")), Some(actions::app::ZOOM_FIT));
        let rotate_reset = MenuItem::new(Some(tr("Rotação 0°")), Some(actions::app::ROTATE_RESET));

        view.append_item(&zoom_actual);
        view.append_item(&zoom_fit);
        view.append_item(&rotate_reset);

        view
    }
}
