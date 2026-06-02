use std::{env, fs, path::PathBuf, sync::{mpsc::Sender, Condvar, Mutex, OnceLock}};

use crate::{audio_player::state_audios::AudioPlayer, backup_process::backup::BackupOutcome, settings::Settings, usb_drive::usb};

#[derive(PartialEq)]
pub enum DestState {
    Waiting,
    Confirm,
    Exit,
}

pub struct DestSemaphore {
    pub state: Mutex<DestState>,
    pub cv: Condvar
}

pub fn dest_state() -> &'static DestSemaphore {
    static STATE: OnceLock<DestSemaphore> = OnceLock::new();
    STATE.get_or_init(|| DestSemaphore {
        state: Mutex::new(DestState::Waiting),
        cv: Condvar::new(),
    })
}


pub fn get_destination(settings: &Settings, mut prev_dest: Option<PathBuf>, prog_ch_tx: Sender<(String, BackupOutcome)>) -> Option<PathBuf> {
    // search for destination only if first time
    let mut dest = match &prev_dest {
        Some(_prev) => None,    // no sense to check immediately, wait for user to change usb
        None => get_dest(&settings),
    };

    let was_missing = dest.is_none();

    // loop till a destination is found, or exit by user
    while dest.is_none() {

        eprintln!("Destination not found or full");
        // audio destination not found or full
        if prev_dest.is_none() {
            let _ = prog_ch_tx.send((String::new(),BackupOutcome::DestNotFound));
            AudioPlayer::new().completion_audio(BackupOutcome::DestNotFound, settings.language);
        } else {
            let _ = prog_ch_tx.send((String::new(),BackupOutcome::StorageFull(String::new())));
            AudioPlayer::new().completion_audio(BackupOutcome::StorageFull(String::new()), settings.language);
            prev_dest = None;
        }
        
        // wait for keyboard interaction
        mki::bind_key(mki::Keyboard::LeftControl, mki::Action::callback_kb(|_key| {
            let ds = dest_state();
            *ds.state.lock().unwrap() = DestState::Confirm;
            ds.cv.notify_one();
        }));
        mki::bind_key(mki::Keyboard::RightControl, mki::Action::callback_kb(|_key| {
            let ds = dest_state();
            *ds.state.lock().unwrap() = DestState::Confirm;
            ds.cv.notify_one();
        }));
        mki::bind_key(mki::Keyboard::Escape, mki::Action::callback_kb(|_key| {
            let ds = dest_state();
            *ds.state.lock().unwrap() = DestState::Exit;
            ds.cv.notify_one();
        }));

        // set to waiting to cancel previous interactions (from GUI), wait for user interaction
        let mut state = dest_state().state.lock().unwrap();
        *state = DestState::Waiting;
        state = dest_state().cv.wait_while(state, |d_state| *d_state == DestState::Waiting).unwrap();

        mki::remove_any_key_bind();

        // if exit close the program
        if *state == DestState::Exit {
            return None;
        }
        *state = DestState::Waiting;
        drop(state);

        dest = get_dest(&settings);
    }
    // "new usb. resume backup" audio
    if was_missing {
        AudioPlayer::new().new_usb_audio(settings.language);
    }

    dest
}


fn get_dest(settings: &Settings) -> Option<PathBuf> {
     // get dest path and check its existence
     let mut dest = match &settings.destination {
        Some(path) => {
            let dest_path = PathBuf::from(path);
            if dest_path.exists() {
                Some(dest_path)
            } else {
                eprintln!("Destination drive doesn't exist: {}", dest_path.to_string_lossy());
                None
            }
        },
        None => None,
    };

    // if path not specified or not found search for connected drives
    let conn_drive_path = match usb::default_drive() {
        Some(drive) => Some(drive.get_path()),
        None => None,
    };

    if dest.is_none() && conn_drive_path.is_some() {
        dest.replace(PathBuf::from(conn_drive_path.unwrap()));
    };

    dest
}


pub fn create_backup_dest_folder(dest: PathBuf, name: &str) -> PathBuf {

    // destination folder
    let mut folder = dest.clone();
    folder.push(name);

    // create dir
    match fs::create_dir(folder.clone()) {
        Ok(_) => (),
        Err(e) => match e.kind() {
            std::io::ErrorKind::AlreadyExists => (),
            _ => panic!("Error creating folder in destination drive.")
        }
    };

    // set user permissions
    if let Ok(metadata) = fs::metadata(env::current_dir().unwrap()) {
        let _ = fs::set_permissions(folder.clone(), metadata.permissions());
    }

    folder
}