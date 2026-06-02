#![windows_subsystem = "windows"]
mod file_categories;

use file_categories::FILE_CATEGORIES;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::env;
use std::io::{Read, Write};
use std::sync::Mutex;
use tauri::State;

const SETTINGS_FILE_PATH: &str = "./settings.json";

#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
pub enum Language {
    EN,
    IT,
}

#[derive(Clone, Copy, Deserialize, Debug, Serialize)]
pub struct ScreenInfo {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SourceSettings {
    pub source_path: String,
    pub categories: Vec<String>,
    pub required_ext: Vec<String>,
    pub excluded_ext: Vec<String>,
    pub unwanted_paths: Vec<String>
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Settings {
    pub language: Language,
    pub sources: Vec<SourceSettings>,
    pub destination: Option<String>,
    pub minimal: bool,
    pub threadpool: bool,
    pub screen_info: ScreenInfo,
}


impl Settings {
    fn load() -> Self {
        // Apri il file
        let mut settings_file = OpenOptions::new()
            .read(true)
            .open(SETTINGS_FILE_PATH)
            .expect("Error in json settings file opening");

        // Leggi il contenuto
        let mut buffer = String::new();
        settings_file
            .read_to_string(&mut buffer)
            .expect("Error in json settings file reading");

        // Deserializza
        Self::from_json(buffer)
    }

    fn store(&self) {
        // Apri / crea il file
        let mut settings_file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(SETTINGS_FILE_PATH)
            .expect("Error in json settings file opening");

        // Scrivi il contenuto serializzato
        settings_file
            .write_all(self.to_json().as_bytes())
            .expect("Error in json settings file writing");
    }

    fn from_json(file_content: String) -> Self {
        serde_json::from_str(&file_content)
            .unwrap_or_else(|e| panic!("Error in json settings deserialization: {}", e))
    }

    fn to_json(&self) -> String {
        serde_json::to_string_pretty(&self)
            .unwrap_or_else(|e| panic!("Error in json settings serialization: {}", e))
    }
}

#[tauri::command]
fn save_settings() {
    let settings = SETTINGS.lock().unwrap();
    settings.store();
}

// Variabile globale settings
lazy_static::lazy_static! {
    static ref SETTINGS: Mutex<Settings> = Mutex::new(Settings::load());
}

#[derive(Debug, Clone, Serialize)]
struct FilePreferences {
    all: bool,
    documents: bool,
    code: bool,
    archive: bool,
    image: bool,
    audio: bool,
    video: bool,
    other: bool,
    unwanted_ext: String,
    desired_ext: String,
    unwanted_paths: String,
}

type PreferencesMap = HashMap<String, FilePreferences>;

struct AppState {
    preferences: Mutex<PreferencesMap>,
    settings: Mutex<Settings>,
}

#[tauri::command]
fn get_preferences(state: State<AppState>) -> PreferencesMap {
    let preferences = state.preferences.lock().unwrap();
    println!("{:?}", *preferences);
    preferences.clone()
}

#[tauri::command]
fn set_preferences(
    state: State<AppState>,
    path: String,
    all: bool,
    documents: bool,
    code: bool,
    archive: bool,
    image: bool,
    audio: bool,
    video: bool,
    other: bool,
    unwanted_ext: String,
    desired_ext: String,
    unwanted_paths: String
) {
    let mut preferences = state.preferences.lock().unwrap();
    if let Some(pref) = preferences.get_mut(&path) {
        pref.all = all;
        pref.documents = documents;
        pref.code = code;
        pref.archive = archive;
        pref.image = image;
        pref.audio = audio;
        pref.video = video;
        pref.other = other;
        pref.unwanted_ext = unwanted_ext.clone();
        pref.desired_ext = desired_ext.clone();
        pref.unwanted_paths = unwanted_paths.clone();
    } else {
        preferences.insert(
            path.clone(),
            FilePreferences {
                all,
                documents,
                code,
                archive,
                image,
                audio,
                video,
                other,
                unwanted_ext: unwanted_ext.clone(),
                desired_ext: desired_ext.clone(),
                unwanted_paths: unwanted_paths.clone()
            },
        );
    }

    // Splitta le stringhe unwanted_ext e desired_ext solo se contengono effettivamente qualcosa
    let unwanted_ext_array: Vec<String> = if !unwanted_ext.is_empty() {
        unwanted_ext.split(',')
            .map(|s| s.trim().to_string())
            .collect()
    } else {
        vec![]
    };

    let desired_ext_array: Vec<String> = if !desired_ext.is_empty() {
        desired_ext.split(',')
            .map(|s| s.trim().to_string())
            .collect()
    } else {
        vec![]
    };

    let unwanted_paths_array: Vec<String> = if !unwanted_paths.is_empty() {
        unwanted_paths.split(',')
            .map(|s| s.trim().to_string())
            .collect()
    } else {
        vec![]
    };

    // Aggiorna anche le impostazioni globali
    let mut settings = SETTINGS.lock().unwrap();
    if let Some(source) = settings.sources.iter_mut().find(|s| s.source_path == path) {
        // Se esiste già una voce con questo path, aggiornala
        source.categories = vec![
            if all {
                "ALL".to_string()
            } else {
                String::new()
            },
            if documents {
                "Documents".to_string()
            } else {
                String::new()
            },
            if code {
                "Code".to_string()
            } else {
                String::new()
            },
            if archive {
                "Archive".to_string()
            } else {
                String::new()
            },
            if image {
                "Image".to_string()
            } else {
                String::new()
            },
            if audio {
                "Audio".to_string()
            } else {
                String::new()
            },
            if video {
                "Video".to_string()
            } else {
                String::new()
            },
            if other {
                "Other".to_string()
            } else {
                String::new()
            },
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();

        // Aggiorna anche le estensioni
        source.required_ext = desired_ext_array;
        source.excluded_ext = unwanted_ext_array;
        source.unwanted_paths=unwanted_paths_array;
    } else {
        // Se il path non esiste nelle impostazioni, aggiungilo
        settings.sources.push(SourceSettings {
            source_path: path.clone(),
            categories: vec![
                if all {
                    "ALL".to_string()
                } else {
                    String::new()
                },
                if documents {
                    "Documents".to_string()
                } else {
                    String::new()
                },
                if code {
                    "Code".to_string()
                } else {
                    String::new()
                },
                if archive {
                    "Archive".to_string()
                } else {
                    String::new()
                },
                if image {
                    "Image".to_string()
                } else {
                    String::new()
                },
                if audio {
                    "Audio".to_string()
                } else {
                    String::new()
                },
                if video {
                    "Video".to_string()
                } else {
                    String::new()
                },
                if other {
                    "Other".to_string()
                } else {
                    String::new()
                },
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect(),
            required_ext: desired_ext_array,
            excluded_ext: unwanted_ext_array,
            unwanted_paths: unwanted_paths_array,
        });
    }
}


#[tauri::command]
fn get_language(state: State<AppState>) -> Language {
    let settings = state.settings.lock().unwrap();
    settings.language
}

#[tauri::command]
fn set_language(state: State<AppState>, new_language: Language) {
    let mut settings = state.settings.lock().unwrap();
    settings.language = new_language;
    SETTINGS.lock().unwrap().language = new_language; // Assicurati di aggiornare anche SETTINGS
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Settings {
    let settings = state.settings.lock().unwrap();
    settings.clone()
}

#[tauri::command]
fn add_path(state: State<AppState>, path: String) {
    let mut settings = SETTINGS.lock().unwrap();

    if settings
        .sources
        .iter()
        .any(|source| source.source_path == path)
    {
        // Se il percorso esiste già, esci dalla funzione
        println!("File path '{}' already exists in settings.", path);
        return;
    }

    let extension = std::path::Path::new(&path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("No_ext")
        .to_string();
    let category = FILE_CATEGORIES.get_category_by_extension(&extension);

    let category_preferences = FilePreferences {
        all: category == "ALL",
        documents: category == "Documents",
        code: category == "Code",
        archive: category == "Archive",
        image: category == "Image",
        audio: category == "Audio",
        video: category == "Video",
        other: category == "Other",
        unwanted_ext: String::new(),
        desired_ext: String::new(),
        unwanted_paths: String::new(),
    };

    let mut preferences = state.preferences.lock().unwrap();
    preferences.insert(path.clone(), category_preferences);

    // Aggiungi il percorso alla configurazione
    settings.sources.push(SourceSettings {
        source_path: path,
        categories: vec![category],
        required_ext: vec![],
        excluded_ext: vec![],
        unwanted_paths: vec![],
    });
}

#[tauri::command]
fn add_directory_path(state: State<AppState>, dir_path: String) {
    // Blocca e controlla se il percorso esiste già nelle impostazioni
    let mut settings = SETTINGS.lock().unwrap();

    if settings
        .sources
        .iter()
        .any(|source| source.source_path == dir_path)
    {
        // Se il percorso esiste già, esci dalla funzione
        println!("Directory path '{}' already exists in settings.", dir_path);
        return;
    }

    // Se non esiste, imposta la categoria "all" a true e rimuove tutte le altre categorie
    let categories = FilePreferences {
        all: true,
        documents: false,
        code: false,
        archive: false,
        image: false,
        audio: false,
        video: false,
        other: false,
        unwanted_ext: String::new(),
        desired_ext: String::new(),
        unwanted_paths: String::new(),
    };

    // Blocca e aggiorna le preferenze con la nuova cartella e le categorie
    let mut preferences = state.preferences.lock().unwrap();
    preferences.insert(dir_path.clone(), categories);

    // Aggiungi la directory alle impostazioni
    settings.sources.push(SourceSettings {
        source_path: dir_path,
        categories: vec!["ALL".to_string()],
        required_ext: vec![],
        excluded_ext: vec![],
        unwanted_paths: vec![],
    });
}

#[tauri::command]
fn remove_path(state: State<AppState>, path: String) {
    let mut preferences = state.preferences.lock().unwrap();
    preferences.remove(&path);

    // Rimuovi anche dalle impostazioni
    let mut settings = SETTINGS.lock().unwrap();
    settings.sources.retain(|source| source.source_path != path);
}


#[tauri::command]
fn reset_preferences(state: State<AppState>) {
    let mut preferences = state.preferences.lock().unwrap();
    preferences.clear();
    let mut settings = SETTINGS.lock().unwrap();
    settings.sources.clear();
    reset_destination(&mut settings);
}

#[tauri::command]
fn get_destination(state: State<AppState>) -> Option<String> {
    let settings = state.settings.lock().unwrap();
    settings.destination.clone()
}

#[tauri::command]
fn set_destination(state: State<AppState>, destination: String) {
    let mut settings = state.settings.lock().unwrap();
    settings.destination = Some(destination.clone());
    SETTINGS.lock().unwrap().destination = Some(destination);
}

#[tauri::command]
fn remove_destination(state: State<AppState>) {
    let mut settings = state.settings.lock().unwrap(); // Ottieni il lock per modificare le impostazioni
    reset_destination(&mut settings); // Usa la funzione esistente per resettare la destinazione
    SETTINGS.lock().unwrap().destination = None; // Assicurati di aggiornare anche SETTINGS
}



fn reset_destination(settings: &mut Settings) {
    settings.destination = None;
}

fn main() {
    // changing current dir to exe's current dir
    env::set_current_dir(env::current_exe().unwrap().parent().unwrap())
        .expect("Could not change directory");

    let settings = Settings::load();
    let mut preferences = HashMap::new();

    for source in &settings.sources {
        let mut categories = FilePreferences {
            all: false,
            documents: false,
            code: false,
            archive: false,
            image: false,
            audio: false,
            video: false,
            other: false,
            unwanted_ext: source.excluded_ext.join(","), // Assegna il valore di excluded_ext a unwanted_ext
            desired_ext: source.required_ext.join(","), // Assegna il valore di required_ext a desired_ext
            unwanted_paths: source.unwanted_paths.join(","), // Assegna il valore di unwanted_ext a desired_ext
        };

        for category in &source.categories {
            match category.as_str() {
                "ALL" => categories.all = true,
                "Documents" => categories.documents = true,
                "Code" => categories.code = true,
                "Archive" => categories.archive = true,
                "Image" => categories.image = true,
                "Audio" => categories.audio = true,
                "Video" => categories.video = true,
                "Other" => categories.other = true,
                _ => (),
            }
        }

        preferences.insert(source.source_path.clone(), categories);
    }

    tauri::Builder::default()
        .manage(AppState {
            preferences: Mutex::new(preferences),
            settings: Mutex::new(settings),
        })
        .invoke_handler(tauri::generate_handler![
            set_preferences,
            save_settings,
            get_preferences,
            add_path,
            add_directory_path,
            remove_path,
            reset_preferences,
            get_settings,
            get_language,
            set_language,
            get_destination,
            set_destination,
            remove_destination
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
