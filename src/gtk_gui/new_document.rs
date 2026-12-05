use crate::{core::document::PagePreset, gtk_gui::i18n::tr};
use gtk::{
    Align, ApplicationWindow, Box, Button, CheckButton, ColorDialogButton, DropDown, Grid, Label,
    Orientation, SpinButton, StringList, Window, gdk::RGBA, glib, prelude::*,
};
use std::{cell::RefCell, rc::Rc};

/// Parâmetros escolhidos no diálogo "Novo documento".
pub struct NewDocumentOptions {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    /// Cor de fundo da camada; `None` = transparente.
    pub background: Option<RGBA>,
}

/// Diálogo modal para criar um documento novo.
///
/// GTK4 não tem `GtkDialog`; a janela é montada com `gtk::Window` +
/// grade de formulário + botões.
pub struct NewDocument {
    window: Window,
    preset: DropDown,
    width_mm: SpinButton,
    height_mm: SpinButton,
    dpi: DropDown,
    bg_check: CheckButton,
    bg_color: ColorDialogButton,
    btn_create: Button,
    btn_cancel: Button,
}

impl NewDocument {
    pub fn new() -> Self {
        let preset_names: Vec<String> = PagePreset::presets()
            .iter()
            .map(|p| p.name.to_string())
            .collect();
        let preset_refs: Vec<&str> = preset_names.iter().map(String::as_str).collect();
        let preset = DropDown::builder()
            .model(&StringList::new(&preset_refs))
            .selected(0)
            .build();

        let width_mm = SpinButton::with_range(1.0, 2000.0, 1.0);
        width_mm.set_digits(1);
        let height_mm = SpinButton::with_range(1.0, 2000.0, 1.0);
        height_mm.set_digits(1);

        // Estado inicial = A4; os campos de mm ficam desabilitados
        // até o usuário escolher "Personalizado".
        let a4 = PagePreset::presets().remove(0);
        width_mm.set_value(a4.width_mm);
        height_mm.set_value(a4.height_mm);
        width_mm.set_sensitive(false);
        height_mm.set_sensitive(false);

        let dpi = DropDown::builder()
            .model(&StringList::new(&["300 dpi", "600 dpi"]))
            .selected(0)
            .build();

        let bg_color = ColorDialogButton::builder()
            .rgba(&RGBA::new(1., 1., 1., 1.))
            .build();
        let bg_check = CheckButton::with_label(tr("Cor de fundo"));
        bg_check.set_active(true);

        // Trocar de preset preenche (e trava) largura/altura em mm;
        // "Personalizado" libera a edição.
        {
            let width = width_mm.clone();
            let height = height_mm.clone();
            preset.connect_selected_notify(move |combo| {
                let idx = combo.selected() as usize;
                match PagePreset::presets().get(idx) {
                    Some(p) if p.is_custom() => {
                        width.set_sensitive(true);
                        height.set_sensitive(true);
                    }
                    Some(p) => {
                        width.set_value(p.width_mm);
                        height.set_value(p.height_mm);
                        width.set_sensitive(false);
                        height.set_sensitive(false);
                    }
                    None => {}
                }
            });
        }
        {
            let color = bg_color.clone();
            bg_check.connect_toggled(move |check| {
                color.set_sensitive(check.is_active());
            });
        }

        let grid = Grid::new();
        grid.set_row_spacing(8);
        grid.set_column_spacing(8);
        grid.attach(&Label::new(Some(tr("Tamanho:"))), 0, 0, 1, 1);
        grid.attach(&preset, 1, 0, 3, 1);
        grid.attach(&Label::new(Some(tr("Largura (mm):"))), 0, 1, 1, 1);
        grid.attach(&width_mm, 1, 1, 1, 1);
        grid.attach(&Label::new(Some(tr("Altura (mm):"))), 2, 1, 1, 1);
        grid.attach(&height_mm, 3, 1, 1, 1);
        grid.attach(&Label::new(Some(tr("Resolução:"))), 0, 2, 1, 1);
        grid.attach(&dpi, 1, 2, 3, 1);
        grid.attach(&bg_check, 0, 3, 1, 1);
        grid.attach(&bg_color, 1, 3, 3, 1);

        let buttons = Box::new(Orientation::Horizontal, 8);
        buttons.set_halign(Align::End);
        buttons.set_margin_top(12);
        let btn_cancel = Button::with_label(tr("Cancelar"));
        let btn_create = Button::with_label(tr("Criar"));
        btn_create.add_css_class("suggested-action");
        buttons.append(&btn_cancel);
        buttons.append(&btn_create);

        let vbox = Box::new(Orientation::Vertical, 0);
        vbox.set_margin_start(12);
        vbox.set_margin_end(12);
        vbox.set_margin_bottom(12);
        vbox.append(&grid);
        vbox.append(&buttons);

        let window = Window::builder()
            .title(tr("Novo documento"))
            .modal(true)
            .default_width(380)
            .resizable(false)
            .build();
        window.set_child(Some(&vbox));

        NewDocument {
            window,
            preset,
            width_mm,
            height_mm,
            dpi,
            bg_check,
            bg_color,
            btn_create,
            btn_cancel,
        }
    }

    /// Mostra o diálogo sobre `parent`; chama `f` com as opções
    /// escolhidas (ou `None` se cancelado/fechado).
    pub fn run<F: FnOnce(Option<NewDocumentOptions>) + 'static>(
        &self,
        parent: &ApplicationWindow,
        f: F,
    ) {
        self.window.set_transient_for(Some(parent));
        let f = Rc::new(RefCell::new(Some(f)));

        let finish =
            |options: Option<NewDocumentOptions>, window: &Window, f: &Rc<RefCell<Option<F>>>| {
                if let Some(f) = f.borrow_mut().take() {
                    f(options);
                }
                window.close();
            };

        // "Criar": converte mm → px conforme preset/dpi escolhidos.
        {
            let (preset, width, height, dpi, check, color, window, f) = (
                self.preset.clone(),
                self.width_mm.clone(),
                self.height_mm.clone(),
                self.dpi.clone(),
                self.bg_check.clone(),
                self.bg_color.clone(),
                self.window.clone(),
                Rc::clone(&f),
            );
            self.btn_create.connect_clicked(move |_| {
                let dpi_val = if dpi.selected() == 1 { 600 } else { 300 };
                let idx = preset.selected() as usize;
                let presets = PagePreset::presets();
                let preset_mm = presets
                    .get(idx)
                    .cloned()
                    .unwrap_or_else(|| presets[0].clone());
                // Quando o preset é "Personalizado", usa os valores
                // digitados nos campos de mm.
                let preset_mm = if preset_mm.is_custom() {
                    PagePreset::custom(width.value(), height.value())
                } else {
                    preset_mm
                };
                let (w, h) = preset_mm.size_px(dpi_val);
                let options = NewDocumentOptions {
                    width: w,
                    height: h,
                    dpi: dpi_val,
                    background: check.is_active().then(|| color.rgba()),
                };
                finish(Some(options), &window, &f);
            });
        }

        // "Cancelar" e o botão X da janela fecham sem criar.
        {
            let (window, f) = (self.window.clone(), Rc::clone(&f));
            self.btn_cancel.connect_clicked(move |_| {
                finish(None, &window, &f);
            });
        }
        {
            let f = Rc::clone(&f);
            self.window.connect_close_request(move |win| {
                finish(None, win, &f);
                glib::Propagation::Proceed
            });
        }

        self.window.present();
    }
}
