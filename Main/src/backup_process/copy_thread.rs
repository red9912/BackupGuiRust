use std::{collections::{HashMap, HashSet}, f64::NAN, fs::{self, Metadata}, path::PathBuf, sync::Arc, time::Instant};

use debug_print::debug_println;
use serde::{Deserialize, Serialize};

use crate::cpu_logger::cpu_time::{get_cpu_time, CpuTimeType};

use super::backup::BackupOutcome;


#[derive(Clone, Deserialize, Serialize, PartialEq)]
pub enum PathOutcome {
    ToBeDone,
    Done,
    NotWanted,
    CopyError,
    MetadataError,
    StorageFull,
    AlreadyCopied,
}

impl PathOutcome {
    pub fn is_dir_to_be_processed(&self) -> bool {
        match &self {
            PathOutcome::AlreadyCopied => true,
            PathOutcome::ToBeDone => true,
            _ => false
        }
    }
}


#[derive(Clone, Deserialize, Serialize)]
pub enum PathType {
    Dir,
    File,
}

pub struct InData {
    pub id: usize,
    pub source_path: PathBuf,
    pub dest_path: PathBuf,
    pub ext_cat: Arc<HashMap<String, String>>,
    pub wanted_ext: HashSet<String>,
    pub unwanted_ext: HashSet<String>,
    pub unwanted_paths: HashSet<PathBuf>,
    pub start_point: Option<PathBuf>,
}

pub struct OutData {
    pub id: usize,
    pub source_path: PathBuf,
    pub dest_path: PathBuf,
    pub cat_ext_cnts: HashMap<String, HashMap<String, (u64, u64)>>,     // file cnt, file size
    pub error_log: HashMap<String, Vec<String>>,
    pub skipped: (u64, u64, u64),       // file cnt, file size, dirs cnt
    pub dirs_cnt: u64,
    pub paths_to_process: Vec<(PathBuf, PathBuf, PathOutcome, PathType)>,   // src, dest
    pub dur: (f64, f64),        // total time, cpu time
    pub outcome: BackupOutcome,
}


pub fn copy(in_data: InData) -> OutData {
    let t_start = Instant::now();
    let t_start_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN);
    let id = in_data.id;

    let source_path = in_data.source_path;
    let dest_path = in_data.dest_path;

    let mut perform_copy = in_data.start_point.clone().is_none();

    let mut paths_to_process: Vec<(PathBuf, PathBuf, PathOutcome, PathType)> = Vec::new();
    let mut processed_files = paths_to_process.clone();
    let (mut index, mut findex) = (0,0);
    let mut skipped = (0u64, 0u64, 0u64);
    let mut dirs_cnt = 0u64;
    
    // auxiliary structures for logging
    let mut cat_ext_cnts: HashMap<String, HashMap<String, (u64, u64)>> = HashMap::new();
    let mut error_log: HashMap<String, Vec<String>> = HashMap::new();
    
    // non-existence source path
    if ! source_path.clone().exists() {
        let outcome = BackupOutcome::SourceNotFound;

        let dur_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN) - t_start_cpu;
        let dur_tot = Instant::now().duration_since(t_start).as_secs_f64();
        let dur = (dur_tot, dur_cpu);

        return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
    }

    // file source specified
    if source_path.is_file() {
        processed_files.push((source_path.clone(), dest_path.clone(), PathOutcome::ToBeDone, PathType::File));

        let mut out = PathOutcome::Done;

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
                        out = copy_file(
                            & dest_path.join(filename),
                            & source_path,
                            & source_path,
                            perform_copy,
                            &mut error_log,
                            &mut cat_ext_cnts,
                            &mut skipped,
                            & in_data.ext_cat, 
                            & wanted_ext,
                            & in_data.unwanted_ext,
                            & metadata,
                            & in_data.start_point,
                            id,
                        );
                        processed_files[findex].2 = out.clone();

                    },
                    None => {
                        log_error(&mut error_log, &source_path, &source_path, "Error in getting filename", "None returned".to_string());
                    }
                }
            },
            Err(e) => {
                log_error(&mut error_log, &source_path, &source_path, "Error getting metadata", e.to_string());
                processed_files[findex].2 = PathOutcome::MetadataError;
            }
        };

        
        let outcome = match out {
            PathOutcome::Done => BackupOutcome::Success,
            PathOutcome::StorageFull => BackupOutcome::StorageFull(source_path.to_string_lossy().to_string()),
            _ => BackupOutcome::SomeErrors,
        };
        
        paths_to_process.append(&mut processed_files);      // no sort, just one element

        let dur_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN) - t_start_cpu;
        let dur_tot = Instant::now().duration_since(t_start).as_secs_f64();
        let dur = (dur_tot, dur_cpu);

        return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
    }
    
    // recursion over directories
    paths_to_process.push((source_path.clone(), dest_path.clone(), PathOutcome::ToBeDone, PathType::Dir));
    while index < paths_to_process.len() {
        let (current_source, current_dest, outcome, _type) = paths_to_process[index].clone();

        if ! outcome.is_dir_to_be_processed() {
            index += 1;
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
                        paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::MetadataError, PathType::Dir));
                    } else {
                        processed_files.push((path.clone(), dest_path.clone(), PathOutcome::MetadataError, PathType::File));
                        findex += 1;
                    }
                    continue;
                }
            };

            // if unwanted, continue
            if in_data.unwanted_paths.contains(path.strip_prefix(&source_path).unwrap()) {
                if path.is_dir() {
                    paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::NotWanted, PathType::Dir));
                    skipped.2 += 1;
                } else {
                    processed_files.push((path.clone(), dest_path.clone(), PathOutcome::NotWanted, PathType::File));
                    findex += 1;
                    skipped.0 += 1;
                    skipped.1 += metadata.len();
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
                                paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::StorageFull, PathType::Dir));
                                
                                let outcome = BackupOutcome::StorageFull(path.to_string_lossy().to_string());
                                
                                paths_to_process.append(&mut processed_files);
                                paths_to_process.sort_by_key(|elem| elem.0.clone());

                                let dur_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN) - t_start_cpu;
                                let dur_tot = Instant::now().duration_since(t_start).as_secs_f64();
                                let dur = (dur_tot, dur_cpu);

                                return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
                            }
                        }

                        paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::CopyError, PathType::Dir));
                        continue;
                    }

                    dirs_cnt += 1;
                } else {
                    // not reached starting point yet
                    paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::AlreadyCopied, PathType::Dir));
                    continue;
                }
            }
            else {
                processed_files.push((path.clone(), dest_path.clone(), PathOutcome::ToBeDone, PathType::File));

                let out = copy_file(
                    & dest_path,
                    & current_source,
                    & path,
                    perform_copy,
                    &mut error_log,
                    &mut cat_ext_cnts,
                    &mut skipped,
                    & in_data.ext_cat, 
                    & in_data.wanted_ext,
                    & in_data.unwanted_ext,
                    & metadata,
                    & in_data.start_point,
                    id,
                );
                processed_files[findex].2 = out.clone();
                findex += 1;
                
                match out {
                    PathOutcome::AlreadyCopied => continue,
                    PathOutcome::Done => (),
                    PathOutcome::CopyError => continue,
                    PathOutcome::NotWanted => continue,
                    PathOutcome::StorageFull => {
                        let outcome = BackupOutcome::StorageFull(path.to_string_lossy().to_string());
                        
                        paths_to_process.append(&mut processed_files);
                        paths_to_process.sort_by_key(|elem| elem.0.clone());

                        let dur_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN) - t_start_cpu;
                        let dur_tot = Instant::now().duration_since(t_start).as_secs_f64();
                        let dur = (dur_tot, dur_cpu);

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
                        paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::MetadataError, PathType::Dir));
                    } else {
                        processed_files[findex-1].2 = PathOutcome::MetadataError;
                    }

                    continue;
                }
            }

            if path.is_dir() {
                // recursively copy sub-folders content
                paths_to_process.push((path.clone(), dest_path.clone(), PathOutcome::ToBeDone, PathType::Dir));
            }
        }

        if paths_to_process[index].2 == PathOutcome::ToBeDone {
            paths_to_process[index].2 = PathOutcome::Done;
        }
        
        // go on
        index += 1;
    }
    
    let outcome =
        if error_log.len() > 0 { BackupOutcome::SomeErrors }
        else { BackupOutcome::Success };
    
    paths_to_process.append(&mut processed_files);
    paths_to_process.sort_by_key(|elem| elem.0.clone());

    let dur_cpu = get_cpu_time(CpuTimeType::Thread).unwrap_or(NAN) - t_start_cpu;
    let dur_tot = Instant::now().duration_since(t_start).as_secs_f64();
    let dur = (dur_tot, dur_cpu);

    return OutData { id, source_path, dest_path, cat_ext_cnts, error_log, skipped, dirs_cnt, paths_to_process, dur, outcome };
}


fn copy_file(
    dest_path: &PathBuf,
    current_source: &PathBuf,
    path: &PathBuf,
    perform_copy: bool,
    error_log: &mut HashMap<String, Vec<String>>,
    cat_ext_cnts: &mut HashMap<String, HashMap<String, (u64, u64)>>,
    skipped: &mut (u64, u64, u64),
    ext_cat: &Arc<HashMap<String, String>>,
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

    // get category
    let category = ext_cat.get(&extension).unwrap_or(&"No category".to_string()).clone();

    // skip if extension is NOT wanted
    if unwanted_ext.contains(&extension) || 
        ! (wanted_ext.contains(&extension) || wanted_ext.contains("ALL"))
    {
        skipped.0 += 1;
        skipped.1 += metadata.len();
        return PathOutcome::NotWanted;
    }

    // copy the file
    match fs::copy(&path, &dest_path) {
        Ok(bytes_copied) => {
            let file_size = metadata.len();
            // compare file size and copied bytes count
            if file_size == bytes_copied {
                let (file_cnt, bytes_cnt) = cat_ext_cnts.entry(category).or_insert(HashMap::new())
                    .entry(extension).or_insert((0, 0));
                *file_cnt += 1;
                *bytes_cnt += bytes_copied;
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


pub fn log_error(
    error_log: &mut HashMap<String, Vec<String>>,
    current_source: &PathBuf,
    path: &PathBuf,
    msg: &str,
    err: String
)    
{
    error_log
        .entry(current_source.to_string_lossy().to_string())
        .or_default()
        .push(format!(
            "{}: {} - {}", msg, path.to_string_lossy(), err
        ));
}