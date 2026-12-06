use std::rc::{Rc, Weak};

use crate::{
    core::document::BlendMode,
    gtk_gui::{floating, i18n::tr},
    program::Program,
};
use gtk::{
    Align, Box, Button, CheckButton, DrawingArea, DropDown, Label, ListBox, ListBoxRow,
    Orientation, Revealer, Scale, ScrolledWindow, Separator, Stack, StackSwitcher, ToggleButton,
    glib, prelude::*,
};

/// Painel lateral flutuante: abas (Camadas, Propriedades) com botão
/// para recolher. As camadas listadas são as do documento real.
///
/// `refresh()` deve ser chamado quando a lista de camadas muda
/// (abrir/criar documento, desfazer, adicionar camada) — nunca de
/// dentro do `draw_func`, que roda na fase de snapshot do GTK.
pub struct SidePanel {
    widget: Box,
    list: ListBox,
    blend: DropDown,
    opacity: Scale,
    program: Rc<Program>,
    drawing: Rc<DrawingArea>,
    this: Weak<SidePanel>,
}

impl SidePanel {
    pub fn build(program: Rc<Program>, drawing: Rc<DrawingArea>) -> Rc<Self> {
        Rc::new_cyclic(|this| {
            let stack = Stack::new();
            let (layers_page, list, blend, opacity) = layers_page(&program, &drawing, this);
            stack.add_titled(&layers_page, Some("layers"), tr("Camadas"));
            stack.add_titled(&properties_page(), Some("props"), tr("Propriedades"));

            let switcher = StackSwitcher::new();
            switcher.set_stack(Some(&stack));
            switcher.set_hexpand(true);

            let collapse = ToggleButton::new();
            collapse.set_icon_name("pan-up-symbolic");
            collapse.set_active(true);
            collapse.set_tooltip_text(Some(tr("Recolher/expandir")));
            collapse.add_css_class("flat");

            let header = Box::new(Orientation::Horizontal, 6);
            header.append(&switcher);
            header.append(&collapse);

            let revealer = Revealer::new();
            revealer.set_transition_type(gtk::RevealerTransitionType::SlideUp);
            revealer.set_reveal_child(true);
            revealer.set_child(Some(&stack));

            let revealer_clone = revealer.clone();
            collapse.connect_toggled(move |b| {
                revealer_clone.set_reveal_child(b.is_active());
                b.set_icon_name(if b.is_active() {
                    "pan-up-symbolic"
                } else {
                    "pan-down-symbolic"
                });
            });

            let panel = floating::panel(Orientation::Vertical, 6);
            panel.append(&header);
            panel.append(&revealer);

            SidePanel {
                widget: panel,
                list,
                blend,
                opacity,
                program,
                drawing,
                this: this.clone(),
            }
        })
    }

    pub fn widget(&self) -> &Box {
        &self.widget
    }

    /// Índice da camada ativa no documento, se houver.
    fn active_index(&self) -> Option<usize> {
        self.program.layers().iter().position(|l| l.active)
    }

    /// Agenda a reconstrução da lista para o próximo ciclo do main
    /// loop. Nunca chamar `rebuild` direto de callbacks de diálogo ou
    /// do `draw_func` — mutar a árvore de widgets nessas fases
    /// corrompe o layout do GTK (warning `insert_after` + panic).
    pub fn refresh(&self) {
        let this = self.this.clone();
        glib::idle_add_local_once(move || {
            if let Some(panel) = this.upgrade() {
                panel.rebuild();
            }
        });
    }

    /// Reconstrói a lista de camadas e sincroniza os controles
    /// (mesclagem/opacidade) com a camada ativa. Só rodar via
    /// [`SidePanel::refresh`], que adia para um contexto seguro.
    fn rebuild(&self) {
        // `remove_all` (gtk_list_box_remove) mantém a lista interna de
        // rows do GtkListBox consistente; `unparent` direto deixa
        // ponteiros pendentes que quebram `row_at_index` depois.
        self.list.remove_all();

        let layers = self.program.layers();
        for (i, info) in layers.iter().enumerate() {
            self.list.append(&self.layer_row(i, info));
        }
        if let Some(row) = self
            .active_index()
            .and_then(|i| self.list.row_at_index(i as i32))
        {
            self.list.select_row(Some(&row));
        }

        if let Some(info) = layers.iter().find(|l| l.active) {
            let blend_idx = match info.blend {
                BlendMode::Normal => 0,
                BlendMode::Multiply => 1,
                BlendMode::Screen => 2,
            };
            self.blend.set_selected(blend_idx);
            self.opacity.set_value(info.opacity * 100.0);
        }
    }

    /// Refresh + repaint: usar após operações que mudam a estrutura
    /// de camadas (adicionar, selecionar).
    fn refresh_and_repaint(&self) {
        self.refresh();
        self.drawing.queue_draw();
    }

    fn layer_row(&self, index: usize, info: &crate::core::app::LayerInfo) -> ListBoxRow {
        let row = ListBoxRow::new();
        let content = Box::new(Orientation::Horizontal, 8);
        content.set_margin_top(4);
        content.set_margin_bottom(4);
        content.set_margin_start(8);

        let visible = CheckButton::new();
        visible.set_active(info.visible);
        visible.set_tooltip_text(Some(tr("Visível")));
        {
            let program = self.program.clone();
            let drawing = self.drawing.clone();
            visible.connect_toggled(move |b| {
                program.set_layer_visible(index, b.is_active());
                drawing.queue_draw();
            });
        }
        content.append(&visible);

        let label = Label::new(Some(info.name.as_str()));
        label.set_xalign(0.0);
        label.set_hexpand(true);
        if info.locked {
            label.add_css_class("dim-label");
        }
        content.append(&label);
        row.set_child(Some(&content));

        let program = self.program.clone();
        let this = self.this.clone();
        row.connect_activate(move |_| {
            program.select_layer(index);
            if let Some(panel) = this.upgrade() {
                panel.refresh_and_repaint();
            }
        });
        row
    }
}

// ---------- construção interna ----------

fn layers_page(
    program: &Rc<Program>,
    drawing: &Rc<DrawingArea>,
    this: &Weak<SidePanel>,
) -> (Box, ListBox, DropDown, Scale) {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(6);

    let list = ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::Single);

    let scroll = ScrolledWindow::new();
    scroll.set_child(Some(&list));
    scroll.set_min_content_height(160);
    scroll.set_min_content_width(220);
    scroll.set_has_frame(true);
    page.append(&scroll);

    // Mesclagem da camada ativa.
    let blend = DropDown::from_strings(&["Normal", "Multiplicar", "Tela"]);
    {
        let program = program.clone();
        let drawing = drawing.clone();
        blend.connect_selected_notify(move |dd| {
            let Some(index) = active_layer_index(&program) else {
                return;
            };
            let mode = match dd.selected() {
                1 => BlendMode::Multiply,
                2 => BlendMode::Screen,
                _ => BlendMode::Normal,
            };
            program.set_layer_blend(index, mode);
            drawing.queue_draw();
        });
    }
    page.append(&blend);

    // Opacidade da camada ativa (0–100%).
    let opacity = Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    opacity.set_draw_value(true);
    opacity.set_value_pos(gtk::PositionType::Right);
    {
        let program = program.clone();
        let drawing = drawing.clone();
        opacity.connect_value_changed(move |s| {
            if let Some(index) = active_layer_index(&program) {
                program.set_layer_opacity(index, s.value() / 100.0);
                drawing.queue_draw();
            }
        });
    }
    page.append(&opacity);

    // Ações de camada.
    let actions = Box::new(Orientation::Horizontal, 4);
    actions.set_halign(Align::Center);
    let btn_add = Button::from_icon_name("list-add-symbolic");
    btn_add.set_tooltip_text(Some(tr("Nova camada")));
    btn_add.add_css_class("flat");
    {
        let program = program.clone();
        let this = this.clone();
        btn_add.connect_clicked(move |_| {
            program.add_layer();
            if let Some(panel) = this.upgrade() {
                panel.refresh_and_repaint();
            }
        });
    }
    actions.append(&btn_add);
    page.append(&Separator::new(Orientation::Horizontal));
    page.append(&actions);

    (page, list, blend, opacity)
}

fn active_layer_index(program: &Program) -> Option<usize> {
    program.layers().iter().position(|l| l.active)
}

fn properties_page() -> Box {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(6);
    page.set_size_request(240, 160);
    page.set_halign(Align::Center);
    page.set_valign(Align::Center);
    page.append(&Label::new(Some(tr(
        "Cores, histórico, navegador…\n(em breve)",
    ))));
    page
}
