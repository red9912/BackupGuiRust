use std::{collections::{HashMap, HashSet, VecDeque}, fs::{self, Metadata}, path::PathBuf};

use debug_print::debug_println;

use super::{backup::BackupOutcome, copy_thread::{log_error, InData, OutData, PathOutcome}};



pub fn copy_min(in_data: InData) -> OutData {
    let id = in_data.id;

    let source_path = in_data.source_path;
    let dest_path = in_data.dest_path;

    let mut perform_copy = in_data.start_point.clone().is_none();

    let mut paths_to_process: VecDeque<(PathBuf, PathBuf, PathOutcome)> = VecDeque::new();
    let mut dirs_cnt = 0u64;
    let mut cnts = (0u64, 0u64);

    // not computed data
    let dur = (0.0, 0.0);
    let skipped = (0u64, 0u64, 0u64);
    
    // auxiliary structures for logging
    let mut cat_ext_cnts: HashMap<String, HashMap<String, (u64, u64)>> = HashMap::new();
    let mut error_log: HashMap<String, Vec<String>> = HashMap::new();
    
    // non-existence source path
    if ! source_path.clone().exists() {
        let outcome = BackupOutcome::SourceNotFound;
        
        let paths_to_process = Vec::new();      // shadow variable
        cat_ext_cnts.entry("ALL".to_string()).or_insert(HashMap::new()).entry("ALL".to_string()).or_insert(cnts);
        
        return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
    }

    // file source specified
    if source_path.is_file() {

        let mut out = PathOutcome::CopyError;

        // get metadata
        match fs::metadata(&source_path) {
            Ok(metadata) => {
                
                // get filename
                match source_path.file_name() {
                    Some(filename) => {

                        // make sure to backup it
                        let mut wanted_ext = HashSet::new();
                        wanted_ext.insert("ALL".to_string());

                        // copy file
                        out = copy_file_min(
                            & dest_path.join(filename),
                            & source_path,
                            & source_path,
                            perform_copy,
                            &mut error_log,
                            &mut cnts,
                            & wanted_ext,
                            & in_data.unwanted_ext,
                            & metadata,
                            & in_data.start_point,
                            id,
                        );

                    },
                    None => {
                        log_error(&mut error_log, &source_path, &source_path, "Error in getting filename", "None returned".to_string());
                    }
                }
            },
            Err(e) => {
                log_error(&mut error_log, &source_path, &source_path, "Error getting metadata", e.to_string());
            }
        };

        
        let outcome = match out {
            PathOutcome::Done => BackupOutcome::Success,
            PathOutcome::StorageFull => BackupOutcome::StorageFull(source_path.to_string_lossy().to_string()),
            _ => BackupOutcome::SomeErrors,
        };
    
        let paths_to_process = Vec::new();      // shadow variable
        cat_ext_cnts.entry("ALL".to_string()).or_insert(HashMap::new()).entry("ALL".to_string()).or_insert(cnts);

        return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
    }
    
    // recursion over directories
    paths_to_process.push_back((source_path.clone(), dest_path.clone(), PathOutcome::ToBeDone));
    while let Some((current_source, current_dest, outcome)) = paths_to_process.pop_front() {

        if ! outcome.is_dir_to_be_processed() {
            continue;
        }

        // if read_dir fails, return the error
        for entry in fs::read_dir(&current_source).unwrap() {

            if entry.is_err() {
                log_error(&mut error_log, &current_source, &current_source, "Error in reading directory entry", entry.unwrap_err().to_string());
                continue;
            }

            let dir_entry = entry.unwrap();
            let path = dir_entry.path();
            let dest_path = current_dest.join(dir_entry.file_name());

            // if path is one at which previous backup stopped, start copy
            if ! perform_copy && in_data.start_point.clone().unwrap() == path {
                perform_copy = true;
            }

            // get metadata
            let metadata = match fs::metadata(&path) {
                Ok(metadata) => metadata,
                Err(e) => {
                    log_error(&mut error_log, &current_source, &path, "Error getting metadata", e.to_string());
                    
                    if path.is_dir() {
                        paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::MetadataError));
                    }
                    continue;
                }
            };

            // if unwanted, continue
            if in_data.unwanted_paths.contains(path.strip_prefix(&source_path).unwrap()) {
                if path.is_dir() {
                    paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::NotWanted));
                }
                continue;
            }

            if path.is_dir() {
                // && sub_folders , if user choice is added
                // if entry is a dir, create that dir in destination if it doesn't exist already
                if perform_copy {
                    // If dir creation returns error, save to log a skip to next entry
                    if let Err(e) = fs::create_dir_all(&dest_path) {
                        debug_println!("Source #{} at {} -> Error: {}, {}, {}",
                            id, path.to_string_lossy(), e, e.kind(), e.raw_os_error().unwrap());

                        log_error(&mut error_log, &current_source, &path, "Error creating directory in destination", e.to_string());

                        #[cfg(target_os = "linux")] let err_code = 28;
                        #[cfg(target_os = "windows")] let err_code = 112;
                        if let Some(code) = e.raw_os_error() {
                            if code == err_code {
                                paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::StorageFull));
                                
                                let outcome = BackupOutcome::StorageFull(path.to_string_lossy().to_string());
                                
                                let paths_to_process = Vec::new();      // shadow variable
                                cat_ext_cnts.entry("ALL".to_string()).or_insert(HashMap::new()).entry("ALL".to_string()).or_insert(cnts);

                                return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
                            }
                        }

                        paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::CopyError));
                        continue;
                    }

                    dirs_cnt += 1;
                } else {
                    // not reached starting point yet
                    paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::AlreadyCopied));
                    continue;
                }
            }
            else {

                let out = copy_file_min(
                    & dest_path,
                    & current_source,
                    & path,
                    perform_copy,
                    &mut error_log,
                    &mut cnts,
                    & in_data.wanted_ext,
                    & in_data.unwanted_ext,
                    & metadata,
                    & in_data.start_point,
                    id,
                );
                
                match out {
                    PathOutcome::AlreadyCopied => continue,
                    PathOutcome::Done => (),
                    PathOutcome::CopyError => continue,
                    PathOutcome::NotWanted => continue,
                    PathOutcome::StorageFull => {
                        let outcome = BackupOutcome::StorageFull(path.to_string_lossy().to_string());
                        
                        let paths_to_process = Vec::new();      // shadow variable
                        cat_ext_cnts.entry("ALL".to_string()).or_insert(HashMap::new()).entry("ALL".to_string()).or_insert(cnts);

                        return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
                    },
                    _ => (),        // unreacheable
                };
            }

            // set permissions
            match fs::set_permissions(&path, metadata.permissions()) {
                Ok(()) => (),
                Err(e) => {
                    log_error(&mut error_log, &current_source, &path, "Error in setting permissions", e.to_string());

                    if path.is_dir() {
                        paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::MetadataError));
                    }

                    continue;
                }
            }

            if path.is_dir() {
                // recursively copy sub-folders content
                paths_to_process.push_back((path.clone(), dest_path.clone(), PathOutcome::ToBeDone));
            }
        }
    }
    
    let outcome =
        if error_log.len() > 0 { BackupOutcome::SomeErrors }
        else { BackupOutcome::Success };
    
    let paths_to_process = Vec::new();      // shadow variable
    cat_ext_cnts.entry("ALL".to_string()).or_insert(HashMap::new()).entry("ALL".to_string()).or_insert(cnts);

    return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
}


fn copy_file_min(
    dest_path: &PathBuf,
    current_source: &PathBuf,
    path: &PathBuf,
    perform_copy: bool,
    error_log: &mut HashMap<String, Vec<String>>,
    cnts: &mut (u64, u64),
    wanted_ext: &HashSet<String>,
    unwanted_ext: &HashSet<String>,
    metadata: &Metadata,
    start_point: &Option<PathBuf>,
    _id: usize,         // unused in release version
) -> PathOutcome
{
    if ! perform_copy {
        return PathOutcome::AlreadyCopied;
    } else if start_point.is_some()     // if none, parent directory will surely exists, since clean backup
        && dest_path.parent().is_some_and(|parent| !parent.exists()) {
        // create file's parents folders, if they don't exist
        if let Err(e) = fs::create_dir_all(dest_path.parent().unwrap()) {
            debug_println!("Source #{} at {} -> Error: {}, {}, {}",
                _id, path.to_string_lossy(), e, e.kind(), e.raw_os_error().unwrap());

            log_error(error_log, current_source, path, "Error creating file's parent directory in destination", e.to_string());

            #[cfg(target_os = "linux")] let err_code = 28;
            #[cfg(target_os = "windows")] let err_code = 112;
            if let Some(code) = e.raw_os_error() {
                if code == err_code {
                    return PathOutcome::StorageFull;
                }
            }

            return PathOutcome::CopyError;
        }
    }

    // get extension
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("No_ext")
        .to_string();

    // skip if extension is NOT wanted
    if unwanted_ext.contains(&extension) || 
        ! (wanted_ext.contains(&extension) || wanted_ext.contains("ALL"))
    {
        return PathOutcome::NotWanted;
    }

    // copy the file
    match fs::copy(&path, &dest_path) {
        Ok(bytes_copied) => {
            let file_size = metadata.len();
            // compare file size and copied bytes count
            if file_size == bytes_copied {
                cnts.0 += 1;
                cnts.1 += bytes_copied;
                return PathOutcome::Done;
            } else {
                log_error(error_log, current_source, path, "File size mismatch", format!("expected: {}, copied: {}", file_size, bytes_copied));
                return PathOutcome::CopyError;
            }
        },
        Err(e) => {            
            debug_println!("Source #{} at {} -> Error: {}, {}, {}",
                _id, path.to_string_lossy(), e.to_string(), e.kind(), e.raw_os_error().unwrap());

            log_error(error_log, current_source, path, "Error copying file", e.to_string());

            #[cfg(target_os = "linux")] let err_code = 28;
            #[cfg(target_os = "windows")] let err_code = 112;
            if let Some(code) = e.raw_os_error() {
                if code == err_code {
                    let _ = fs::remove_file(&dest_path);    // try to remove it

                    return PathOutcome::StorageFull;
                }
            }

            return PathOutcome::CopyError;
        }
    }
}