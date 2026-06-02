use std::{collections::HashMap, fs::{self, OpenOptions}, io::{Read, Write}, path::Path};

use display_info::DisplayInfo;
use serde::{Deserialize, Serialize};
use serde_json;


const SETTINGS_FILE_PATH: &str = "settings.json";


#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct ScreenInfo {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

impl Default for ScreenInfo {
    fn default() -> Self {
        use winit::{event_loop::EventLoop,window::Window};
        
        // Create an EventLoop
        let event_loop = EventLoop::new().unwrap();
        
        // Create window
        let window_attributes = Window::default_attributes().with_visible(false).with_active(false);
        #[allow(deprecated)]
        let window = event_loop.create_window(window_attributes).unwrap();

        // Get screen resolution in physical pixels
        let monitor_handle = window.primary_monitor();
        if let Some(monitor) = monitor_handle {
            let size = monitor.size();
            println!("Screen resolution: {}x{}", size.width, size.height);

            Self {
                x_min: 0, x_max: size.width as i32,
                y_min: 0, y_max: size.height as i32
            }
        } else {
            // Cannot retrieve monitor info, trying another method
            let display_info = DisplayInfo::all()
                .expect("Error in getting DisplayInfo in default settings");
        
            Self {
                x_min: 0, x_max: display_info[0].width as i32,
                y_min: 0, y_max: display_info[0].height as i32,
            }
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub enum Language {
    EN,
    IT,
}

impl Default for Language {
    fn default() -> Self {
        Language::EN
    }
}


#[derive(Deserialize, Serialize)]
pub struct SourceSettings {
    pub source_path: String,
    pub categories: Vec<String>,
    pub required_ext: Vec<String>,
    pub excluded_ext: Vec<String>,
    pub unwanted_paths: Vec<String>,
}


#[derive(Deserialize, Serialize)]
pub struct Settings {
    pub language: Language,
    pub sources: Vec<SourceSettings>,
    pub destination: Option<String>,
    pub minimal: bool,
    pub threadpool: bool,
    pub screen_info: ScreenInfo,
}

impl Settings {

    pub fn is_installed() -> bool {
        Path::new(SETTINGS_FILE_PATH).exists()
    }

    pub fn create() {
        Settings::default().store();
    }

    pub fn remove() -> bool {
        if fs::remove_file(SETTINGS_FILE_PATH).is_ok() {
            return true;
        }
        false
    }
    
    pub fn load() -> Self {
        // check if file exists, otherwise create it
        if ! Path::new(SETTINGS_FILE_PATH).exists() {
            panic!("Settings file settings.json not found")
        }

        // open file
        let mut settings_file = OpenOptions::new()
            .read(true)
            .open(SETTINGS_FILE_PATH)
            .expect("Error in json settings file opening");
    
        // read content
        let mut buffer = String::new();
        settings_file.read_to_string(&mut buffer)
            .expect("Error in json settings file reading");

        // deserialize
        Self::from_json(buffer)
    }

    pub fn store(&self) {
        // open / create file
        let mut settings_file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(SETTINGS_FILE_PATH)
            .expect("Error in json settings file opening");

        // write serialized
        settings_file.write_fmt(format_args!("{}", self.to_json()))
            .expect("Error in json settings file writing");
    }

    fn from_json(file_content: String) -> Self {
        match serde_json::from_str(&file_content) {
            Ok(settings) => settings,
            Err(e) => panic!("Error in json settings deserialization: {}", e),
        }
    }

    fn to_json(&self) -> String {
        match serde_json::to_string_pretty(&self) {
            Ok(file_content) => file_content,
            Err(e) => panic!("Error in json settings serialization: {}", e),
        }
    }   
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            sources: Vec::new(),
            destination: None,
            minimal: false,
            threadpool: false,
            screen_info: ScreenInfo::default(),
        }
    }
}


pub fn get_categ_extens() -> HashMap<String, Vec<String>> {
    const FILE_NAME: &str = "cat_ext.json";

    // read default categories -> extension file
    let mut cat_ext_file = OpenOptions::new()
        .read(true)
        .open(FILE_NAME)
        .expect("Error in default category->extension json file opening");

    let mut buffer = String::new();
    cat_ext_file.read_to_string(&mut buffer)
        .expect("Error in default category->extension json file reading");

    serde_json::from_str(&buffer)
        .expect("Error in default category->extension json file deserialization")
}