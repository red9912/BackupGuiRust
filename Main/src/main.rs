// Comment for testing purposes
#![windows_subsystem = "windows"]
use debug_print::debug_println;
use std::{
    env, sync::mpsc::channel, thread, time::Duration
};
use structopt::StructOpt;

mod pattern_detection;
use pattern_detection::{
    patt_detect::set_pattern_detect,
    patt_detect_state::{pattern_state, PatternState},
};

mod cpu_logger;
use cpu_logger::cpu_log::cpu_usage_logger;

mod audio_player;
use audio_player::state_audios::AudioPlayer;

mod settings;
use settings::Settings;

mod auto_launch;
use auto_launch::startup_launch::{disable_startup_autolaunch, install, terminate_service};

mod backup_process;
use backup_process::backup::{backup, run_backup_process};
use window_spawner::window;

mod usb_drive;

mod window_spawner;

#[derive(StructOpt)]
struct Opt {
    #[structopt(long)]
    uninstall: bool,

    #[structopt(long)]
    backup: bool,

    #[structopt(long)]
    run: bool,

    #[structopt(long)]
    kill: bool,
}

fn main() {
    
    // force to use xwayland in wayland environment
    #[cfg(target_os = "linux")]
    env::remove_var("WAYLAND_DISPLAY");
    
    // changing current dir to exe's current dir
    env::set_current_dir(env::current_exe().unwrap().parent().unwrap())
        .expect("Could not change directory");
    
    
    // get command line arguments
    let opt = Opt::from_args();

    
    // uninstallation mode
    if opt.uninstall {
        // remove auto-launch configuration and settings
        let _password = disable_startup_autolaunch();
        Settings::remove();
        
        #[cfg(target_os = "windows")]
        terminate_service();

        #[cfg(target_os = "linux")]
        auto_launch::startup_launch::kill(_password);

        return;
    }

    // launch kill as sudo
    if opt.kill {
        terminate_service();
        return;
    }
    
    // backup mode
    if opt.backup {
        let (prog_ch_tx, prog_ch_rx) = channel();
        let (close_tx, close_rx) = channel();
        let lang = Settings::load().language;
        
        let b_handle = thread::spawn(move || {

            let outcome = backup(prog_ch_tx, close_tx);
            
            // reproducing completion audio
            AudioPlayer::new().completion_audio(outcome.clone(), lang);

            if let Some(err) = outcome.is_error() {
                panic!("Error in backup process: {}", err);
            }
            
            println!("{}", outcome.to_string());
        });

        window::progress_window(prog_ch_rx, close_rx, lang);
        b_handle.join().unwrap_or(());

        return;
    }
    
    
    // if not installed, install the program
    if ! opt.run {
        if ! Settings::is_installed() {
            install();
            return;
        } else {
            window::error_window(String::from("Program is already running!"));
            return;
        }
    }
    
    
    println!("Init begin");

    // spawn panic listener thread
    window::panic_listener();
    
    // CPU usage logger
    let _c_thread_hanle = cpu_usage_logger("cpu_log.csv", 120);

    // thread to listen for pattern
    let _pd_thread_handle = set_pattern_detect();

    println!("Init end");


    loop {
        // wait till confirmation phase
        let lock = pattern_state()
            .cv
            .wait_while(pattern_state().state.lock().unwrap(), |state| {
                !state.is_confirming()
            })
            .unwrap();
        drop(lock);

        // get settings, which may be changed by GUI
        let settings = Settings::load();
        
        let lang = settings.language;

        // confirmation: with pattern or with GUI
        println!("WAIT FOR CONFIRMATION");
        AudioPlayer::new().confirmation_audio(lang);
        
        let (tx_confirm, rx_confirm) = channel();
        let (tx_wclose, rx_wclose) = channel();
        
        #[cfg(target_os = "windows")]
        let (hwndtx, hwndrx) = channel();
        
        let timeout_tx_confirm = tx_confirm.clone();
        thread::spawn(move || {
            // confirmation timeout
            let lock = pattern_state()
                .cv
                .wait_timeout_while(
                    pattern_state().state.lock().unwrap(),
                    Duration::from_secs(21),
                    |state| state.is_confirming(),
                )
                .unwrap();

            // send to main whether it timed out or not
            let _ = timeout_tx_confirm.send(!lock.1.timed_out());

            // check if window still alive and, if it is, send 'true' to kill it
            if let Ok(_) = tx_wclose.send(true) {
                debug_println!("Closing window");
            } else {
                debug_println!("Window already closed");
            }
        });

        #[cfg(target_os = "windows")]
        window::confirmation_window(tx_confirm, rx_wclose, hwndtx, lang);

        #[cfg(not(target_os = "windows"))]
        window::confirmation_window(tx_confirm, rx_wclose, lang);

        // if on windows, force close the window (thank you microsoft...)
        #[cfg(target_os = "windows")]
        if let Ok(hwnd) = hwndrx.recv() {
            println!("Forcing window closing on Windows!");
            unsafe {
                let _ret = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd.unwrap());
            }
        }

        // first to send (timeout thread or window) decides confirmation or cancellation
        if let Ok(confirm) = rx_confirm.recv() {
            if !confirm {
                let mut lock = pattern_state().state.lock().unwrap();
                debug_println!("Confirming -> Waiting (timeout)");

                *lock = PatternState::Waiting;
                drop(lock);

                // reproducing cancellation audio
                AudioPlayer::new().cancellation_audio(lang);

                continue;
            }
        }
        // backup procedure confirmed

        // reproducing activation audio
        AudioPlayer::new().activation_audio(lang);

        // run backup process and get result
        println!("BACKUP STARTED");

        let backup_handle = thread::spawn(|| run_backup_process());


        // wait for backup termination
        let res = backup_handle.join().unwrap();
        if res.is_err() {
            AudioPlayer::new().completion_audio(backup_process::backup::BackupOutcome::FatalError("".to_string()), lang)
        }
        println!("BACKUP DONE");


        *pattern_state().state.lock().unwrap() = PatternState::Waiting;
        debug_println!("Confirmed -> Waiting");

    }
}
