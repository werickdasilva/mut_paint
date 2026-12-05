use std::path::PathBuf;

use crate::gtk_gui::i18n::tr;
use gtk::{
    ApplicationWindow, FileDialog, FileFilter,
    gio::{Cancellable, prelude::FileExt},
};

/// Diálogo "Exportar PNG": escolha do arquivo de destino.
pub struct SaveImage {
    dialog: FileDialog,
}

impl SaveImage {
    pub fn new() -> Self {
        let filters = Self::default_filters();

        let dialog = FileDialog::builder()
            .default_filter(&filters)
            .accept_label(tr("Exportar"))
            .title(tr("Exportar PNG"))
            .modal(true)
            .build();

        SaveImage { dialog }
    }

    pub fn run<F: Fn(Option<PathBuf>) + 'static>(&self, window: &ApplicationWindow, f: F) {
        self.dialog
            .save(Some(window), None::<&Cancellable>, move |result| {
                if let Ok(file) = result {
                    f(file.path());
                }
            });
    }

    fn default_filters() -> FileFilter {
        let filters = FileFilter::new();
        filters.add_mime_type("image/png");
        filters.set_name(Some("PNG"));
        filters
    }
}
