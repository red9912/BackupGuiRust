use std::{sync::mpsc::{channel, Receiver, Sender}, thread, time::Instant};

use eframe::egui::{self, vec2, Align, Button, Color32, IconData, Layout, ProgressBar, RichText};

#[cfg(target_os = "windows")]
use winit::raw_window_handle::HasWindowHandle;

use crate::{audio_player::state_audios::AudioPlayer, backup_process::{backup::BackupOutcome, destination::{dest_state, DestState}}, settings::{Language, Settings}};

pub fn error_window(message: String) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([350.0, 175.0])
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_title("Emergency-backup")
            .with_resizable(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(get_icon()),
        centered: true,
        follow_system_theme: false,
        ..Default::default()
    };
    eframe::run_native(
        "Emergency-backup",
        options,
        Box::new(|_cc| Ok(Box::new(AdApp::new(message)))),
    )
    .expect("Error creating window");
}

struct AdApp {
    message: String,
}

impl AdApp {
    fn new(msg: String) -> Self {
        AdApp {
            message: msg
        }
    }

}


impl eframe::App for AdApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered_justified(|ui| {
                ui.add_space(ui.available_height() / 3.);
                let info = &self.message;
                ui.label(RichText::new(info).color(Color32::WHITE).size(15.));
                ui.add_space(ui.available_height() / 3.);
            });
            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                ui.horizontal_centered(|ui| {
                    let b = Button::new(RichText::new("OK").size(13.).strong())
                        .fill(Color32::from_rgb(0, 120, 220))
                        .min_size(vec2(35., 30.));
                    if ui.add(b).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }
}

#[cfg(target_os = "windows")]
pub fn confirmation_window(tx: Sender<bool>, rx: Receiver<bool>, hwndtx: Sender<Option<windows::Win32::Foundation::HWND>>, lang: Language) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([350.0, 175.0])
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_title("Emergency-backup")
            .with_resizable(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(get_icon()),
        centered: true,
        run_and_return: true,
        follow_system_theme: false,
        ..Default::default()
    };
    eframe::run_native(
        "Emergency-backup",
        options,
        Box::new(move |_cc| Ok(Box::new(CApp::new(tx, rx, hwndtx, lang)))),
    )
    .expect("Error creating window");
}

#[cfg(not(target_os = "windows"))]
pub fn confirmation_window(tx: Sender<bool>, rx: Receiver<bool>, lang: Language) {
    #[cfg(feature = "wayland")]
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullscreen(true)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_title("Emergency-backup")
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(get_icon()),
        centered: true,
        run_and_return: true,
        follow_system_theme: false,
        ..Default::default()
    };

    #[cfg(not(feature = "wayland"))]
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([350.0, 175.0])
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_title("Emergency-backup")
            .with_resizable(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(get_icon()),
        centered: true,
        run_and_return: true,
        follow_system_theme: false,
        ..Default::default()
    };

    eframe::run_native(
        "Emergency-backup",
        options,
        Box::new(move |_cc| Ok(Box::new(CApp::new(tx, rx, lang)))),
    )
    .expect("Error creating window");
}

struct CApp {
    start: Instant,
    tx: Sender<bool>,
    rx: Receiver<bool>,
    #[cfg(target_os = "windows")]
    hwndtx: Sender<Option<windows::Win32::Foundation::HWND>>,
    language: Language
}

impl CApp {
    #[cfg(target_os = "windows")]
    fn new(tx: Sender<bool>, rx: Receiver<bool>, hwndtx: Sender<Option<windows::Win32::Foundation::HWND>>, language: Language) -> Self {
        CApp { start: Instant::now(), tx, rx, hwndtx, language }
    }

    #[cfg(not(target_os = "windows"))]
    fn new(tx: Sender<bool>, rx: Receiver<bool>, language: Language) -> Self {
        CApp { start: Instant::now(), tx, rx, language }
    }

    fn info_text(&self) -> &'static str {
        match self.language {
            Language::EN => "Please confirm the backup procedure.",
            Language::IT => "Si prega di confermare la procedura di backup."
        }
    }

    fn confirm_button(&self) -> &'static str {
        match self.language {
            Language::EN => "Confirm",
            Language::IT => "Conferma"
        }
    }

    fn cancel_button(&self) -> &'static str {
        match self.language {
            Language::EN => "Cancel",
            Language::IT => "Annulla"
        }
    }
}

impl eframe::App for CApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let timer = Instant::now().duration_since(self.start).as_secs();
        let info = self.rx.try_recv();
        if info.is_ok_and(|exit| exit) {
            #[cfg(target_os = "windows")]
            {
                let hwnd = get_hwnd(_frame);
                let _ = self.hwndtx.send(hwnd);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered_justified(|ui| {
                ui.add_space(ui.available_height() / 3.);
                ui.label(
                    RichText::new(self.info_text())
                        .color(Color32::WHITE)
                        .size(15.),
                );
                let countdown = if timer <= 20 { 20 - timer } else { 0 }.to_string(); // just making sure it won't go negative, or 20-timer would panic (it's u64)
                ui.colored_label(Color32::RED, RichText::new(countdown).size(16.0).strong());
                ui.add_space(ui.available_height() / 3.);
            });
            ui.with_layout(Layout::bottom_up(Align::RIGHT), |ui| {
                ui.horizontal_centered(|ui| {
                    let a = Button::new(RichText::new(self.confirm_button()).size(13.).strong())
                        .fill(Color32::from_rgb(0, 120, 220))
                        .min_size(vec2(35., 25.));
                    let b =
                        Button::new(RichText::new(self.cancel_button()).size(13.)).min_size(vec2(35., 25.));
                    if ui.add(b).clicked()  || timer > 20 {
                        let _ = self.tx.send(false);
                        #[cfg(target_os = "windows")]
                        {
                            let hwnd = get_hwnd(_frame);
                            let _ = self.hwndtx.send(hwnd);
                        }
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.add(a).clicked() {
                        let _ = self.tx.send(true);
                        #[cfg(target_os = "windows")]
                        {
                            let hwnd = get_hwnd(_frame);
                            let _ = self.hwndtx.send(hwnd);
                        }   
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
        ctx.request_repaint_after_secs(0.3);
    }
}

#[cfg(target_os = "windows")]
fn get_hwnd(_frame: &mut eframe::Frame) -> Option<windows::Win32::Foundation::HWND> {
    let hwnd: Option<windows::Win32::Foundation::HWND> = if cfg!(windows) {
        let winit::raw_window_handle::RawWindowHandle::Win32(handle) = _frame.window_handle().unwrap().as_raw() else {
            panic!("Unsupported platform");
        };
        Some(windows::Win32::Foundation::HWND(handle.hwnd.into()))
    } else {
        None
    };
    hwnd
}

pub fn panic_listener() {
    // new thread because set_hook()/take_hook() won't allow panicking in the thread where called
    thread::spawn(move || {
        let default_panic = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            thread::spawn(move ||{
                AudioPlayer::new().error_audio();
            });
            if let Some(message) = info.payload().downcast_ref::<&str>(){
                error_window(message.to_string());
            } else if let Some(message) = info.payload().downcast_ref::<String>(){
                error_window(message.clone());
            }
            default_panic(info);
        }));
        loop {
            // sleep forever, goodnight
            let (_tx, rx) = channel::<()>();
            let _x = rx.recv();
        }
    });
}

pub fn progress_window(data_rx: Receiver<(String, BackupOutcome)>, close_rx: Receiver<()>, lang: Language) {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([450.0, 250.0])
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_title("Emergency-backup")
            .with_resizable(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_icon(get_icon()),
        centered: true,
        follow_system_theme: false,
        ..Default::default()
    };
    eframe::run_native(
        "Emergency-backup",
        options,
        Box::new(move |_cc| Ok(Box::new(ProgApp::new(data_rx, close_rx, lang)))),
    )
    .expect("Error creating window");
}

struct ProgApp {
    finish: Option<Instant>, 
    text: String,
    total: f32,
    current: f32,
    source: Option<String>,
    destination: Option<String>,
    error: Option<BackupOutcome>,
    data_rx: Receiver<(String, BackupOutcome)>,
    close_rx: Receiver<()>,
    language: Language
}

impl ProgApp {
    fn new(data_rx: Receiver<(String, BackupOutcome)>, close_rx: Receiver<()>, language: Language) -> Self {
        ProgApp {
            finish: None,
            text: String::from(Self::running(language)),
            total: Settings::load().sources.len() as f32,
            current: 0.,
            source: None,
            destination: None,
            error: None,
            data_rx,
            close_rx,
            language
        }
    }

    fn new_drive(&self, outcome: BackupOutcome) -> &'static str {
        match outcome {
            BackupOutcome::DestNotFound => {
                match self.language {
                    Language::EN => "No destination drive found.\n\nWaiting for new USB drive...",
                    Language::IT => "Nessuna unità di destinazione trovata.\n\nIn attesa di una nuova unità USB..."
                }
            },
            BackupOutcome::StorageFull(_) => {
                match self.language {
                    Language::EN => "Current destination drive storage is full.\n\nWaiting for new USB drive...",
                    Language::IT => "La memoria dell'unità di destinazione corrente è piena.\n\nIn attesa di una nuova unità USB..."
                }
            },
            _ => ""
        }
    }

    fn dest_text(&self) -> &'static str {
        match self.language {
            Language::EN => "Destination:",
            Language::IT => "Destinazione:"
        }
    }

    fn src_text(&self) -> &'static str {
        match self.language {
            Language::EN => "Last copied source:",
            Language::IT => "Ultima sorgente copiata:"
        }
    }

    fn running(lang: Language) -> &'static str {
        match lang {
            Language::EN => "Backup in progress...",
            Language::IT => "Backup in corso..."
        }
    }

    fn completed(&self) -> &'static str {
        match self.language {
            Language::EN => "Backup completed!",
            Language::IT => "Backup completato!"
        }
    }
    
}

impl eframe::App for ProgApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.close_rx.try_recv().is_ok() || self.total == 0. {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.error.is_some() {
            ctx.input(|i|{
                if i.modifiers.ctrl {
                    let ds = dest_state();
                    *ds.state.lock().unwrap() = DestState::Confirm;
                    ds.cv.notify_one();
                } else if i.key_pressed(egui::Key::Escape) {
                    let ds = dest_state();
                    *ds.state.lock().unwrap() = DestState::Exit;
                    ds.cv.notify_one();
                }
            })
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let bar = ProgressBar::new(self.current / self.total).show_percentage().fill(Color32::from_rgb(0, 120, 220));
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height()/8.);
                ui.heading(RichText::new(self.text.clone()).color(Color32::WHITE).weak());
                ui.add_space(ui.available_height()/10.);
                ui.add(bar);
                if let Some(outcome) = self.error.clone() {
                    ui.add_space(ui.available_height()/3.);
                    ui.label(RichText::new(self.new_drive(outcome)).strong().color(Color32::WHITE));
                } else {
                    ui.add_space(ui.available_height()/4.);
                    if let Some(dest) = &self.destination {
                        ui.horizontal_wrapped(|ui|{
                            ui.label(RichText::new(self.dest_text()).strong().color(Color32::WHITE));
                            ui.label(RichText::new(dest).monospace().color(Color32::WHITE));
                        });
                    }
                    ui.add_space(ui.available_height()/10.);
                    if let Some(src) = &self.source {
                        ui.horizontal_wrapped(|ui|{
                            ui.label(RichText::new(self.src_text()).strong().color(Color32::WHITE));
                            ui.label(RichText::new(src).monospace().color(Color32::WHITE));
                        });
                    }
                }
                if self.total != 0. && self.current == self.total && self.finish.is_none() {
                    self.finish = Some(Instant::now());
                    self.text = String::from(self.completed());
                }
                if let Ok((path, outcome)) = self.data_rx.try_recv() {
                    if outcome.is_storage_full() || outcome.is_dest_not_found() {
                        self.error = Some(outcome);
                        self.destination = None;
                    } else if self.destination.is_some() {
                        self.error = None;
                        self.current += 1.;
                        self.source = Some(path);
                        ctx.request_repaint();
                    } else {
                        self.error = None;
                        self.destination = Some(path);
                    }
                }
            });
        });
        if let Some(finish_time) = self.finish {
            let timer = Instant::now().duration_since(finish_time).as_secs();
            if timer >= 10 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ctx.request_repaint_after_secs(1.);
        } else {
            ctx.request_repaint_after_secs(0.3);
        }
    }
}

fn get_icon() -> IconData {
    use std::env;
    let path = "icons/icon.png";
    let icon_image = image::open(env::current_exe().unwrap().parent().unwrap().join(path));
    match icon_image {
        Err(_) => return IconData::default(),
        Ok(icon) => {
            let width = icon.width();
            let height = icon.height();
            let icon_rgba8 = icon.into_rgba8().to_vec();
            return IconData {
                rgba: icon_rgba8,
                width,
                height,
            }
        }
    }
}