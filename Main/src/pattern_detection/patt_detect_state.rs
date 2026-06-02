use std::{sync::{Condvar, Mutex, MutexGuard, OnceLock}, thread, time::Duration};
use debug_print::debug_println;

use crate::settings::ScreenInfo;


static TOLERANCE_FACT: f32 = 0.1;


#[derive(PartialEq)]
pub enum PatternState {
    Waiting,
    Detecting(usize),
    Confirming(usize),
    Confirmed,
}

impl PatternState {
    pub fn is_waiting(&self) -> bool {
        match &self {
            PatternState::Waiting => true,
            _ => false,
        }
    }

    pub fn is_detecting(&self) -> bool {
        match &self {
            PatternState::Detecting(_v) => true,
            _ => false,
        }
    }

    pub fn is_confirming(&self) -> bool {
        match &self {
            PatternState::Confirming(_v) => true,
            _ => false,
        }
    }

    pub fn _is_confirmed(&self) -> bool {
        match &self {
            PatternState::Confirmed => true,
            _ => false,
        }
    }


    #[rustfmt::skip]
    pub fn state_update(&mut self, expected_curr_state: PatternState) -> bool {
        if *self != expected_curr_state {
            return false;
        }

        match self {
            Self::Waiting => *self = Self::Detecting(0),
            Self::Detecting(v) => {
                if *v + 1 > 3 { *self = Self::Confirming(0); }
                else { *v += 1; }
            }
            Self::Confirming(v) => {
                if *v + 1 > 3 { *self = Self::Confirmed; }
                else { *v += 1; }
            }
            Self::Confirmed => *self = Self::Waiting,
        }

        true
    }
}

pub struct PatterSemaphore {
    pub state: Mutex<PatternState>,
    pub cv: Condvar,
}

pub fn pattern_state() -> &'static PatterSemaphore {
    static STATE: OnceLock<PatterSemaphore> = OnceLock::new();
    STATE.get_or_init(|| PatterSemaphore {
        state: Mutex::new(PatternState::Waiting),
        cv: Condvar::new(),
    })
}

enum DisplayCorner {
    LeftTop,
    RightTop,
    LeftBottom,
    RightBottom,
}

impl DisplayCorner {
    fn is_at_corner(&self, x: i32, y: i32, screen_info: ScreenInfo, tol: i32) -> bool {
        match &self {
            Self::LeftTop => 
                x <= screen_info.x_min + tol
                && y <= screen_info.y_min + tol,
            Self::RightTop =>
                x >= screen_info.x_max - tol
                && y <= screen_info.y_min + tol,
            Self::LeftBottom =>
                x <= screen_info.x_min + tol
                && y >= screen_info.y_max - tol,
            Self::RightBottom =>
                x >= screen_info.x_max - tol
                && y >= screen_info.y_max - tol,
        }
    }
}

pub fn waiting_sm_logic(mut state: MutexGuard<PatternState>, x: i32, y: i32, screen_info: ScreenInfo) {
    let tol = ((TOLERANCE_FACT / 2.0) * screen_info.x_max as f32) as i32;

    if DisplayCorner::LeftTop.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Waiting) {
            debug_println!("Waiting -> Detecting");
            detecting_timeout();
        }
    }
}

fn detecting_timeout() {
    thread::spawn(|| {
        let mut lock = pattern_state().cv.wait_timeout_while(
            pattern_state().state.lock().unwrap(),
            Duration::from_secs(30),
            |state| state.is_detecting()
        ).unwrap();

        if lock.1.timed_out() {
            *lock.0 = PatternState::Waiting;
            debug_println!("Detecting -> Waiting (timeout)");
        } else {
            debug_println!("Killed detecting timeout checker thread");
        }
    });
}

pub fn detecting_sm_logic(mut state: MutexGuard<PatternState>, x: i32, y: i32, screen_info: ScreenInfo) {
    let tol = (TOLERANCE_FACT * screen_info.x_max as f32) as i32;

    if DisplayCorner::RightTop.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Detecting(0)) {
            debug_println!("Detecting: 0 -> 1");
        }
    } else if DisplayCorner::RightBottom.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Detecting(1)) {
            debug_println!("Detecting: 1 -> 2");
        }
    } else if DisplayCorner::LeftBottom.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Detecting(2)) {
            debug_println!("Detecting: 2 -> 3");
        }
    } else if DisplayCorner::LeftTop.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Detecting(3)) {
            debug_println!("Detecting -> Confirming");
            pattern_state().cv.notify_all();
        }
    }
    // if inside screen, not in border, exit detection
    else if
        x > screen_info.x_min + tol
        && x < screen_info.x_max - tol
        && y > screen_info.y_min + tol
        && y < screen_info.y_max - tol
    {
        debug_println!("Detecting -> Waiting");
        *state = PatternState::Waiting;
        pattern_state().cv.notify_all();
    }
}

pub fn confirming_sm_logic(mut state: MutexGuard<PatternState>, x: i32, y: i32, screen_info: ScreenInfo) {
    let tol = (TOLERANCE_FACT * screen_info.x_max as f32) as i32;

    if DisplayCorner::LeftBottom.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Confirming(0)) {
            debug_println!("Confirming: 0 -> 1");
        }
    } else if DisplayCorner::RightBottom.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Confirming(1)) {
            debug_println!("Confirming: 1 -> 2");
        }
    } else if DisplayCorner::RightTop.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Confirming(2)) {
            debug_println!("Confirming: 2 -> 3");
        }
    } else if DisplayCorner::LeftTop.is_at_corner(x, y, screen_info, tol) {
        if state.state_update(PatternState::Confirming(3)) {
            debug_println!("Confirming -> Confirmed");
            pattern_state().cv.notify_all();
        }
    }
    // if inside screen, not in border, exit detection
    else if
        *state != PatternState::Confirming(0)       // during audio let user go outside
        && x > screen_info.x_min + tol
        && x < screen_info.x_max - tol
        && y > screen_info.y_min + tol
        && y < screen_info.y_max - tol
    {
        debug_println!("Confirming -> Waiting");
        *state = PatternState::Waiting;
        pattern_state().cv.notify_all();
    }
}