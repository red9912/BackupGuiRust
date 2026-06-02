use std::{collections::HashMap, fs::OpenOptions, io::Read};
use lazy_static::lazy_static;

pub struct FileCategories {
    pub categories: HashMap<String, String>,
}

const CAT_EXT_FILE_PATH: &str = "./cat_ext.json";

impl FileCategories {
    pub fn new() -> Self {
        let cat_ext = get_categ_extens();

        let mut ext_cat: HashMap<String, String> = HashMap::new();
    
        for (category, exts) in &cat_ext {
            for ext in exts {
                ext_cat.insert(ext.clone(), category.clone());
            }
        }

        FileCategories { categories: ext_cat }
    }

    pub fn get_category_by_extension(&self, extension: &str) -> String {
        self.categories.get(extension).unwrap_or(&"ALL".to_string()).clone()
    }
}

lazy_static! {
    pub static ref FILE_CATEGORIES: FileCategories = FileCategories::new();
}


pub fn get_categ_extens() -> HashMap<String, Vec<String>> {

    // read default categories -> extension file
    let mut cat_ext_file = OpenOptions::new()
        .read(true)
        .open(CAT_EXT_FILE_PATH)
        .expect("Error in default category->extension json file opening");

    let mut buffer = String::new();
    cat_ext_file.read_to_string(&mut buffer)
        .expect("Error in default category->extension json file reading");

    serde_json::from_str(&buffer)
        .expect("Error in default category->extension json file deserialization")
}
