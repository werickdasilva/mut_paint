use crate::{
    core::{event::AppEvents, input::PointerEvent},
    gtk_gui::{
        actions, floating, history_bar, i18n::tr, menu, new_document::NewDocument,
        open_image::OpenImage, save_image::SaveImage, side_panel::SidePanel, tool_options,
        tool_palette,
    },
    program::Program,
};
use gtk::{
    AlertDialog, Align, Application, ApplicationWindow, DrawingArea, EventControllerMotion,
    EventControllerScroll, EventControllerScrollFlags, GestureClick, Label, Overlay, Stack,
    gio::{
        Cancellable, SimpleAction,
        prelude::{ActionExt, ActionMapExt, ApplicationExt},
    },
    glib::{self, VariantType, clone, prelude::Cast, variant::ToVariant},
    prelude::{DrawingAreaExtManual, GtkApplicationExt, GtkWindowExt, WidgetExt},
};
use std::{cell::Cell, rc::Rc};

const TOOL_PAN_ID: &str = "builtin.pan";
const TOOL_BRUSH_ID: &str = "builtin.brush";

pub struct MainWindow {
    gtk_app: Application,
    window: ApplicationWindow,
    drawing: Rc<DrawingArea>,
    program: Rc<Program>,
    label_zoom: Rc<Label>,
    label_rotate: Rc<Label>,
    options_stack: Stack,
    side_panel: Rc<SidePanel>,
    /// Painéis flutuantes escondidos juntos pelo F10 (modo imersivo).
    ui_widgets: Vec<gtk::Widget>,
}

impl MainWindow {
    pub fn new(gtk_app: &Application, program: Rc<Program>) -> Self {
        let label_zoom = Rc::new(Label::new(Some(program.zoom_view().as_str())));
        let label_rotate = Rc::new(Label::new(Some(program.rotate_view().as_str())));

        let drawing = Rc::new(DrawingArea::builder().hexpand(true).vexpand(true).build());

        // O canvas ocupa a janela inteira; os painéis flutuam por cima.
        let overlay = Overlay::new();
        overlay.set_child(Some(drawing.as_ref()));

        let menu_panel = menu::build();
        let palette = tool_palette::build();
        let (options, options_stack) =
            tool_options::build(program.clone(), label_zoom.clone(), label_rotate.clone());
        let side_panel = SidePanel::build(program.clone(), drawing.clone());
        let history = history_bar::build();

        floating::place(&overlay, &menu_panel, Align::Start, Align::Start);
        floating::place(&overlay, &options, Align::Center, Align::Start);
        floating::place(&overlay, side_panel.widget(), Align::End, Align::Start);
        floating::place(&overlay, &palette, Align::Start, Align::Center);
        floating::place(&overlay, &history, Align::Start, Align::End);

        let ui_widgets: Vec<gtk::Widget> = vec![
            menu_panel.upcast(),
            options.upcast(),
            side_panel.widget().clone().upcast(),
            palette.upcast(),
            history.upcast(),
        ];

        let window = ApplicationWindow::builder()
            .application(gtk_app)
            .default_width(1200)
            .default_height(750)
            .title("MutPaint")
            .child(&overlay)
            .build();

        MainWindow {
            gtk_app: gtk_app.clone(),
            window,
            drawing,
            program,
            label_zoom,
            label_rotate,
            options_stack,
            side_panel,
            ui_widgets,
        }
    }

    pub fn open_image(&self) {
        let window = self.window();
        let program = self.program.clone();
        let drawing = self.drawing.clone();
        let side_panel = self.side_panel.clone();

        let action = SimpleAction::new(actions::OPEN_IMAGE, None);
        action.connect_activate(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            #[strong]
            side_panel,
            move |_, _| {
                let window_clone = window.clone();
                OpenImage::new().run(
                    &window,
                    clone!(
                        #[strong]
                        program,
                        #[strong]
                        drawing,
                        #[strong]
                        side_panel,
                        move |path| {
                            if let Some(path) = path {
                                match program.open_image(&path) {
                                    Ok(()) => {
                                        side_panel.refresh();
                                        drawing.queue_draw();
                                    }
                                    Err(err) => {
                                        let dialog = AlertDialog::builder()
                                            .message(tr("Não foi possível abrir a imagem"))
                                            .detail(&err)
                                            .modal(true)
                                            .build();
                                        dialog.choose(
                                            Some(&window_clone),
                                            None::<&Cancellable>,
                                            |_| {},
                                        );
                                    }
                                }
                            }
                        }
                    ),
                );
            }
        ));

        self.gtk_app.add_action(&action);
        self.gtk_app
            .set_accels_for_action(actions::app::OPEN_IMAGE, &["<Ctrl>O"]);
    }

    pub fn new_document(&self) {
        let window = self.window();
        let program = self.program.clone();
        let drawing = self.drawing.clone();
        let side_panel = self.side_panel.clone();

        let action = SimpleAction::new(actions::NEW_DOCUMENT, None);
        action.connect_activate(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            #[strong]
            side_panel,
            move |_, _| {
                NewDocument::new().run(
                    &window,
                    clone!(
                        #[strong]
                        program,
                        #[strong]
                        drawing,
                        #[strong]
                        side_panel,
                        move |options| {
                            if let Some(options) = options {
                                program.new_document(
                                    options.width,
                                    options.height,
                                    options.dpi,
                                    options.background,
                                );
                                side_panel.refresh();
                                drawing.queue_draw();
                            }
                        }
                    ),
                );
            }
        ));

        self.gtk_app.add_action(&action);
        self.gtk_app
            .set_accels_for_action(actions::app::NEW_DOCUMENT, &["<Ctrl>N"]);
    }

    pub fn export_png(&self) {
        let window = self.window();
        let program = self.program.clone();
        let drawing = self.drawing.clone();

        let action = SimpleAction::new(actions::EXPORT_PNG, None);
        action.connect_activate(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, _| {
                let window_clone = window.clone();
                SaveImage::new().run(
                    &window,
                    clone!(
                        #[strong]
                        program,
                        #[strong]
                        drawing,
                        move |path| {
                            if let Some(path) = path {
                                match program.export_png(&path) {
                                    Ok(()) => drawing.queue_draw(),
                                    Err(err) => {
                                        let dialog = AlertDialog::builder()
                                            .message(tr("Não foi possível exportar a imagem"))
                                            .detail(&err)
                                            .modal(true)
                                            .build();
                                        dialog.choose(
                                            Some(&window_clone),
                                            None::<&Cancellable>,
                                            |_| {},
                                        );
                                    }
                                }
                            }
                        }
                    ),
                );
            }
        ));

        self.gtk_app.add_action(&action);
        self.gtk_app
            .set_accels_for_action(actions::app::EXPORT_PNG, &["<Ctrl><Shift>S"]);
    }

    /// Desfazer/refazer — delegam ao `History` do `App`.
    fn register_edit_actions(&self) {
        // Registrados manualmente para também sincronizar o painel de
        // camadas (o `on_register_action` só injeta program+drawing).
        for (name, accels, redo) in [
            (actions::UNDO, &["<Ctrl>Z"][..], false),
            (actions::REDO, &["<Ctrl><Shift>Z"][..], true),
        ] {
            let action = SimpleAction::new(name, None);
            action.connect_activate(clone!(
                #[strong(rename_to = program)]
                self.program,
                #[strong(rename_to = drawing)]
                self.drawing,
                #[strong(rename_to = side_panel)]
                self.side_panel,
                move |_, _| {
                    if redo {
                        program.redo();
                    } else {
                        program.undo();
                    }
                    side_panel.refresh();
                    drawing.queue_draw();
                }
            ));
            self.gtk_app.add_action(&action);
            self.gtk_app
                .set_accels_for_action(&format!("app.{}", name), accels);
        }
    }

    /// F10: mostra/esconde todos os painéis flutuantes (modo imersivo).
    fn register_toggle_ui(&self) {
        let action = SimpleAction::new(actions::TOGGLE_UI, None);
        let visible = Cell::new(true);
        let widgets = self.ui_widgets.clone();
        action.connect_activate(move |_, _| {
            let v = !visible.get();
            visible.set(v);
            for w in &widgets {
                w.set_visible(v);
            }
        });
        self.gtk_app.add_action(&action);
        self.gtk_app
            .set_accels_for_action(actions::app::TOGGLE_UI, &["F10"]);
    }

    /// Intercepta o fechamento da janela: se houver alterações não
    /// salvas, pergunta antes (Salvar / Descartar / Cancelar).
    pub fn confirm_close(&self) {
        let window = self.window.clone();
        let program = self.program.clone();
        // `true` depois que o usuário já decidiu — evita loop ao
        // chamar `close()` de novo dentro do callback.
        let confirmed = Rc::new(Cell::new(false));

        self.window.connect_close_request(move |win| {
            if confirmed.get() || !program.is_dirty() {
                return glib::Propagation::Proceed;
            }

            let buttons: &[&str] = &[tr("Salvar"), tr("Descartar"), tr("Cancelar")];
            let dialog = AlertDialog::builder()
                .message(tr("Salvar alterações?"))
                .detail(tr("O documento tem alterações não salvas."))
                .modal(true)
                .buttons(buttons)
                .cancel_button(2)
                .default_button(0)
                .build();

            let (program, confirmed, win) = (program.clone(), confirmed.clone(), win.clone());
            let (choose_parent, window_inner) = (window.clone(), window.clone());
            dialog.choose(
                Some(&choose_parent),
                None::<&Cancellable>,
                move |response| {
                    match response {
                        // "Salvar": abre o diálogo de exportar; sucesso fecha.
                        Ok(0) => {
                            let (program, confirmed, win) =
                                (program.clone(), confirmed.clone(), win.clone());
                            let parent = window_inner.clone();
                            let dialog_parent = window_inner.clone();
                            SaveImage::new().run(&parent, move |path| {
                                if let Some(path) = path {
                                    match program.export_png(&path) {
                                        Ok(()) => {
                                            confirmed.set(true);
                                            win.close();
                                        }
                                        Err(err) => {
                                            let dialog = AlertDialog::builder()
                                                .message(tr("Não foi possível exportar a imagem"))
                                                .detail(&err)
                                                .modal(true)
                                                .build();
                                            dialog.choose(
                                                Some(&dialog_parent),
                                                None::<&Cancellable>,
                                                |_| {},
                                            );
                                        }
                                    }
                                }
                            });
                        }
                        // "Descartar": fecha sem salvar.
                        Ok(1) => {
                            confirmed.set(true);
                            win.close();
                        }
                        // "Cancelar" ou fechar o diálogo: não faz nada.
                        _ => {}
                    }
                },
            );

            glib::Propagation::Stop
        });
    }

    pub fn exit(&self) {
        let window = self.window.clone();
        let action = SimpleAction::new(actions::EXIT, None);
        action.connect_activate(clone!(
            #[strong]
            window,
            move |_, _| {
                // Fecha a janela — passa pela confirmação de alterações.
                window.close();
            }
        ));

        self.gtk_app.add_action(&action);
        self.gtk_app
            .set_accels_for_action(actions::app::EXIT, &["<Ctrl>Q"]);

        // Quando a janela fecha de vez, encerra o aplicativo.
        let app = self.gtk_app.clone();
        self.window.connect_destroy(move |_| {
            app.quit();
        });
    }

    pub fn window(&self) -> ApplicationWindow {
        self.window.clone()
    }

    pub fn show(&self) {
        self.window.present();
    }

    pub fn start(&self) {
        self.connect_events();
        self.drawing_events();
        self.start_status_sync();
        self.window.set_title(Some(&self.program.title()));
        self.show();
    }

    /// Sincroniza título da janela e labels de zoom/rotação.
    ///
    /// Roda num timer fora do `draw_func` de propósito: alterar widgets
    /// durante o snapshot do GTK causa relayout e o warning
    /// "Trying to snapshot ... without a current allocation".
    fn start_status_sync(&self) {
        let program = self.program.clone();
        let window = self.window.clone();
        let label_zoom = self.label_zoom.clone();
        let label_rotate = self.label_rotate.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(150), move || {
            let title = program.title();
            if window.title().as_deref() != Some(title.as_str()) {
                window.set_title(Some(&title));
            }
            let zoom = program.zoom_view();
            if label_zoom.text().as_str() != zoom {
                label_zoom.set_label(&zoom);
            }
            let rotate = program.rotate_view();
            if label_rotate.text().as_str() != rotate {
                label_rotate.set_label(&rotate);
            }
            glib::ControlFlow::Continue
        });
    }

    pub fn connect_events(&self) {
        self.new_document();
        self.open_image();
        self.export_png();
        self.register_edit_actions();
        self.register_toggle_ui();
        self.confirm_close();
        self.register_zoom_action();
        self.register_rotate_action();
        self.register_tools_action();
        self.exit();
    }

    pub fn drawing_events(&self) {
        let motion = EventControllerMotion::new();
        let gesture = GestureClick::new();
        let scroll = EventControllerScroll::new(EventControllerScrollFlags::all());

        let program = self.program.clone();
        let drawing = self.drawing.clone();

        motion.connect_motion(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, x, y| {
                program.on_event(AppEvents::PointerMove(PointerEvent::mouse(x, y)));
                if program.state.borrow().needs_paint() {
                    drawing.queue_draw();
                    program.state.borrow_mut().stop_request_paint();
                }
            }
        ));

        gesture.connect_pressed(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, _, x, y| {
                program.on_event(AppEvents::PointerDown(PointerEvent::mouse(x, y)));
                if program.state.borrow().needs_paint() {
                    drawing.queue_draw();
                    program.state.borrow_mut().stop_request_paint();
                }
            }
        ));
        gesture.connect_released(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, _, x, y| {
                program.on_event(AppEvents::PointerUp(PointerEvent::mouse(x, y)));
                if program.state.borrow().needs_paint() {
                    drawing.queue_draw();
                    program.state.borrow_mut().stop_request_paint();
                }
            }
        ));

        scroll.connect_scroll(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, dx, dy| {
                program.on_event(AppEvents::Scroll {
                    delta_x: dx,
                    delta_y: dy,
                });
                if program.state.borrow().needs_paint() {
                    drawing.queue_draw();
                    program.state.borrow_mut().stop_request_paint();
                }
                return glib::Propagation::Proceed;
            }
        ));

        drawing.add_controller(motion);
        drawing.add_controller(gesture);
        drawing.add_controller(scroll);
        let program = self.program.clone();
        drawing.set_draw_func(clone!(
            #[strong]
            program,
            move |_, ctx, width, height| {
                program.draw(ctx, width as f64, height as f64);
            }
        ));
    }

    pub fn register_zoom_action(&self) {
        self.on_register_action(
            actions::ZOOM_IN,
            &["<Ctrl>plus"],
            clone!(
                #[strong(rename_to = label_zoom)]
                self.label_zoom,
                move |program, drawing| {
                    program.zoom_in();
                    drawing.queue_draw();
                    label_zoom.set_label(program.zoom_view().as_str());
                }
            ),
        );
        self.on_register_action(
            actions::ZOOM_FIT,
            &["<Ctrl>9"],
            clone!(
                #[strong(rename_to = label_zoom)]
                self.label_zoom,
                move |program, drawing| {
                    program.zoom_fit();
                    drawing.queue_draw();
                    label_zoom.set_label(program.zoom_view().as_str());
                }
            ),
        );
        self.on_register_action(
            actions::ZOOM_ACTUAL,
            &["<Ctrl>0"],
            clone!(
                #[strong(rename_to = label_zoom)]
                self.label_zoom,
                move |program, drawing| {
                    program.zoom_actual();
                    drawing.queue_draw();
                    label_zoom.set_label(program.zoom_view().as_str());
                }
            ),
        );
        self.on_register_action(
            actions::ROTATE_RESET,
            &["<Ctrl>R"],
            clone!(
                #[strong(rename_to = label_rotate)]
                self.label_rotate,
                move |program, drawing| {
                    program.rotate_reset();
                    drawing.queue_draw();
                    label_rotate.set_label(program.rotate_view().as_str());
                }
            ),
        );
        self.on_register_action(
            actions::ZOOM_OUT,
            &["<Ctrl>minus"],
            clone!(
                #[strong(rename_to = label_zoom)]
                self.label_zoom,
                move |program, drawing| {
                    program.zoom_out();
                    drawing.queue_draw();
                    label_zoom.set_label(program.zoom_view().as_str());
                }
            ),
        );
    }

    fn register_rotate_action(&self) {
        self.on_register_action(
            actions::ROTATE_LEFT,
            &[],
            clone!(
                #[strong(rename_to = label_rotate)]
                self.label_rotate,
                move |program, drawing| {
                    program.rotate_left();
                    drawing.queue_draw();
                    label_rotate.set_label(program.rotate_view().as_str());
                }
            ),
        );
        self.on_register_action(
            actions::ROTATE_RIGHT,
            &[],
            clone!(
                #[strong(rename_to = label_rotate)]
                self.label_rotate,
                move |program, drawing| {
                    program.rotate_right();
                    drawing.queue_draw();
                    label_rotate.set_label(program.rotate_view().as_str());
                }
            ),
        );
    }

    pub fn register_tools_action(&self) {
        let options_stack = self.options_stack.clone();
        let tool_action = self.on_register_statefull_action(
            actions::TOGGLE_ACTION,
            TOOL_PAN_ID,
            move |_, new_tool, program, _| {
                program.set_tool(new_tool);
                // Troca a página de opções junto com a ferramenta.
                options_stack.set_visible_child_name(new_tool);
            },
        );
        self.on_register_action(
            actions::TOOL_PAN,
            &["space"],
            clone!(
                #[strong]
                tool_action,
                move |_, _| {
                    tool_action.change_state(&TOOL_PAN_ID.to_variant());
                }
            ),
        );
        self.on_register_action(
            actions::TOOL_BRUSH,
            &["<Ctrl>B"],
            clone!(
                #[strong]
                tool_action,
                move |_, _| {
                    tool_action.change_state(&TOOL_BRUSH_ID.to_variant());
                }
            ),
        );
    }

    pub fn on_register_action<F: Fn(Rc<Program>, Rc<DrawingArea>) + 'static>(
        &self,
        name: &str,
        accels: &[&str],
        f: F,
    ) {
        let action = SimpleAction::new(name, None);
        action.connect_activate(clone!(
            #[strong(rename_to = program)]
            self.program,
            #[strong(rename_to = drawing)]
            self.drawing,
            move |_, _| {
                f(program.clone(), drawing.clone());
            }
        ));

        self.gtk_app.add_action(&action);

        if !accels.is_empty() {
            self.gtk_app
                .set_accels_for_action(format!("app.{}", name).as_str(), accels);
        }
    }

    pub fn on_register_statefull_action<F>(
        &self,
        name: &str,
        initial_state: &str,
        f: F,
    ) -> Rc<SimpleAction>
    where
        F: Fn(&SimpleAction, &str, Rc<Program>, Rc<DrawingArea>) + 'static,
    {
        let state_type = VariantType::new("s").unwrap();
        let initial_variant = initial_state.to_variant();
        let action = SimpleAction::new_stateful(name, Some(&state_type), &initial_variant);
        action.set_state(&initial_variant);

        action.connect_change_state(clone!(
            #[strong(rename_to = program)]
            self.program,
            #[strong(rename_to = drawing)]
            self.drawing,
            move |action, value| {
                let value = value.expect("É obrigatorio ter um valor");
                let new_tool = value.to_string();
                f(
                    action,
                    new_tool.trim_matches('\''),
                    program.clone(),
                    drawing.clone(),
                );
                action.set_state(value);
            }
        ));

        let rc_action = Rc::new(action);
        self.gtk_app.add_action(rc_action.as_ref());
        rc_action
    }
}
