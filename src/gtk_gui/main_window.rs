use crate::{
    core::{event::AppEvents, input::PointerEvent},
    gtk_gui::{
        actions, i18n::tr, new_document::NewDocument, open_image::OpenImage, save_image::SaveImage,
    },
    program::Program,
};
use gtk::{
    AlertDialog, Application, ApplicationWindow, Button, CenterBox, DrawingArea,
    EventControllerMotion, EventControllerScroll, EventControllerScrollFlags, GestureClick, Label,
    Orientation, ToggleButton,
    gio::{
        Cancellable, SimpleAction,
        prelude::{ActionExt, ActionMapExt, ApplicationExt},
    },
    glib::{self, VariantType, clone, variant::ToVariant},
    prelude::{
        BoxExt, DrawingAreaExtManual, GtkApplicationExt, GtkWindowExt, ToggleButtonExt, WidgetExt,
    },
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
    btn_pan: ToggleButton,
}

impl MainWindow {
    pub fn new(gtk_app: &Application, program: Rc<Program>) -> Self {
        let vbox = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .hexpand(true)
            .vexpand(true)
            .build();
        let label_zoom = Rc::new(Label::new(Some(program.zoom_view().as_str())));
        let label_rotate = Rc::new(Label::new(Some(program.rotate_view().as_str())));
        let header_bar = Self::make_header_bar(label_zoom.clone(), label_rotate.clone());

        let drawing = DrawingArea::builder().hexpand(true).vexpand(true).build();
        let drawing = Rc::new(drawing);
        let (tool_bar, btn_pan) = Self::make_tool_bar();
        let area_drawing = gtk::Box::new(Orientation::Horizontal, 0);
        area_drawing.append(&tool_bar);
        area_drawing.append(drawing.as_ref());

        vbox.append(&header_bar);
        vbox.append(&area_drawing);

        let window = ApplicationWindow::builder()
            .application(gtk_app)
            .default_width(700)
            .default_height(500)
            .title("MutPaint")
            .show_menubar(true)
            .child(&vbox)
            .build();

        MainWindow {
            gtk_app: gtk_app.clone(),
            window,
            drawing: Rc::clone(&drawing),
            program: Rc::clone(&program),
            label_zoom,
            label_rotate,
            btn_pan,
        }
    }

    fn make_header_bar(label: Rc<Label>, rotate: Rc<Label>) -> CenterBox {
        let btn_open_image = Button::builder()
            .icon_name("insert-image")
            .tooltip_text(tr("Abrir imagem"))
            .action_name(actions::app::OPEN_IMAGE)
            .build();

        let start_widget = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .build();
        let btn_new_document = Button::builder()
            .icon_name("document-new")
            .tooltip_text(tr("Novo documento"))
            .action_name(actions::app::NEW_DOCUMENT)
            .build();
        start_widget.append(&btn_new_document);
        start_widget.append(&btn_open_image);

        let center_widget = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .build();
        let btn_zoom_in = Button::builder()
            .icon_name("zoom-in")
            .tooltip_markup(tr("Aproximar"))
            .action_name(actions::app::ZOOM_IN)
            .build();
        let btn_zoom_out = Button::builder()
            .icon_name("zoom-out")
            .tooltip_markup(tr("Afastar"))
            .action_name(actions::app::ZOOM_OUT)
            .build();
        let btn_rotate_left = Button::builder()
            .icon_name("object-rotate-left-symbolic")
            .tooltip_markup(tr("Girar para a esquerda"))
            .action_name(actions::app::ROTATE_LEFT)
            .build();
        let btn_rotete_right = Button::builder()
            .icon_name("object-rotate-right-symbolic")
            .tooltip_markup(tr("Girar para a direita"))
            .action_name(actions::app::ROTATE_RIGHT)
            .build();
        center_widget.append(&btn_zoom_in);
        center_widget.append(label.as_ref());
        center_widget.append(&btn_zoom_out);
        center_widget.append(&btn_rotate_left);
        center_widget.append(rotate.as_ref());
        center_widget.append(&btn_rotete_right);

        CenterBox::builder()
            .css_classes(["tool-bar"])
            .start_widget(&start_widget)
            .center_widget(&center_widget)
            .height_request(40)
            .build()
    }

    fn make_tool_bar() -> (gtk::Box, ToggleButton) {
        let column = gtk::Box::new(Orientation::Vertical, 0);

        let pan = ToggleButton::builder()
            .icon_name("tool-pan")
            .tooltip_text(tr("Mover"))
            .action_name(actions::app::TOGGLE_ACTION)
            .action_target(&TOOL_PAN_ID.to_variant())
            .build();
        let brush = ToggleButton::builder()
            .icon_name("tool-brush")
            .tooltip_text(tr("Pincel"))
            .action_name(actions::app::TOGGLE_ACTION)
            .action_target(&TOOL_BRUSH_ID.to_variant())
            .build();

        brush.set_group(Some(&pan));

        column.append(&pan);
        column.append(&brush);

        (column, pan)
    }

    pub fn open_image(&self) {
        let window = self.window();
        let program = self.program.clone();
        let drawing = self.drawing.clone();

        let action = SimpleAction::new(actions::OPEN_IMAGE, None);
        action.connect_activate(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, _| {
                let window_clone = window.clone();
                OpenImage::new().run(
                    &window,
                    clone!(
                        #[strong]
                        program,
                        #[strong]
                        drawing,
                        move |path| {
                            if let Some(path) = path {
                                match program.open_image(&path) {
                                    Ok(()) => drawing.queue_draw(),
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

        let action = SimpleAction::new(actions::NEW_DOCUMENT, None);
        action.connect_activate(clone!(
            #[strong]
            program,
            #[strong]
            drawing,
            move |_, _| {
                NewDocument::new().run(
                    &window,
                    clone!(
                        #[strong]
                        program,
                        #[strong]
                        drawing,
                        move |options| {
                            if let Some(options) = options {
                                program.new_document(
                                    options.width,
                                    options.height,
                                    options.dpi,
                                    options.background,
                                );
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
        self.btn_pan.set_active(true);
        self.window.set_title(Some(&self.program.title()));
        self.show();
    }

    pub fn connect_events(&self) {
        self.new_document();
        self.open_image();
        self.export_png();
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
        let window = self.window();
        drawing.set_draw_func(clone!(
            #[strong]
            program,
            #[strong]
            window,
            move |_, ctx, width, height| {
                window.set_title(Some(&program.title()));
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
        let tool_action = self.on_register_statefull_action(
            actions::TOGGLE_ACTION,
            TOOL_PAN_ID,
            |_, new_tool, program, _| {
                program.set_tool(new_tool);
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
