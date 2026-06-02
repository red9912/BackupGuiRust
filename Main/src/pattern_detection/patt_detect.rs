use std::{sync::{Mutex, OnceLock}, thread::{self, JoinHandle}};
use rdev::{listen, Event, EventType};

use super::patt_detect_state::{detecting_sm_logic, confirming_sm_logic, pattern_state, waiting_sm_logic};
use crate::settings::{ScreenInfo, Settings};


fn screen_info_wrapper() -> &'static Mutex<ScreenInfo> {
    static STATE: OnceLock<Mutex<ScreenInfo>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Settings::load().screen_info))
}

pub fn set_pattern_detect()-> JoinHandle<()> {
    // wayland workaround for detecting
    #[cfg(feature = "wayland")]
    {
        use mki::{register_hotkey, Keyboard};
        use crate::pattern_detection::patt_detect_state::PatternState;

        register_hotkey(&[Keyboard::LeftControl, Keyboard::CapsLock], || {
            let mut state = pattern_state().state.lock().unwrap();
            if state.is_waiting() {
                *state = PatternState::Confirming(0);
            }
            drop(state);
            pattern_state().cv.notify_all();
        });

        register_hotkey(&[Keyboard::RightControl, Keyboard::CapsLock], || {
            let mut state = pattern_state().state.lock().unwrap();
            if state.is_waiting() {
                *state = PatternState::Confirming(0);
            }
            drop(state);
            pattern_state().cv.notify_all();
        });
    }

    // listen to mouse events
    thread::spawn(|| {
        match listen(callback) {
            Ok(()) => (),
            Err(e) => eprintln!("Error in listen to callback: {:?}", e),
        }
    })
}

fn callback(event: Event) {
    
    match event.event_type {
        
        EventType::MouseMove { x, y } => {
            // get screen information from global variable
            let screen_info = screen_info_wrapper().lock().unwrap().clone();

            // action based on state
            let state = pattern_state().state.lock().unwrap();
            
            if state.is_waiting() {
                waiting_sm_logic(state, x as i32, y as i32, screen_info);
            }
            else if state.is_detecting() {
                detecting_sm_logic(state, x as i32, y as i32, screen_info);
            }
            else if state.is_confirming() {
                confirming_sm_logic(state, x as i32, y as i32, screen_info);
            }
        },

        _ => (),
    }
}
