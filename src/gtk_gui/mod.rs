pub mod actions;
pub(crate) mod floating;
mod history_bar;
pub(crate) mod i18n;
mod main_window;
mod menu;
mod new_document;
mod open_image;
mod save_image;
mod side_panel;
mod tool_options;
mod tool_palette;

use crate::{gtk_gui::main_window::MainWindow, program::Program};
use gtk::{
    Application, CssProvider, gdk,
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib::clone,
};
use std::rc::Rc;

const APP_ID: &str = "mut_paint.MutPaint";

pub struct GtkGui {
    main_window: Rc<MainWindow>,
}

impl GtkGui {
    pub fn start(program: Rc<Program>) {
        let application = Application::builder().application_id(APP_ID).build();
        application.connect_startup(|_| {
            css_loader();
            icon_theme_loader();
        });
        application.connect_activate(clone!(
            #[strong]
            program,
            move |gtk_app| {
                let gui = GtkGui {
                    main_window: Rc::new(MainWindow::new(gtk_app, Rc::clone(&program))),
                };

                gui.build_ui();
            }
        ));
        application.run();
    }

    fn build_ui(&self) {
        self.main_window.start();
    }
}

pub fn css_loader() {
    let provider = CssProvider::new();
    provider.load_from_resource("/mut_paint/MutPaint/style.css");

    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("Could not connect to a display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

pub fn icon_theme_loader() {
    let display = gdk::Display::default().expect("Could not connect to a display");
    let icon_theme = gtk::IconTheme::for_display(&display);
    icon_theme.add_resource_path("/mut_paint/MutPaint/icons");
}
