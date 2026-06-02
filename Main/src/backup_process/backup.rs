use std::{
    collections::{HashMap, HashSet}, env, f64::NAN, fs, path::PathBuf, process::Command, sync::{mpsc::Sender, Arc}, time::Instant
};

use debug_print::debug_println;
use serde::{Deserialize, Serialize};
use sysinfo::{CpuRefreshKind, RefreshKind, System};

use crate::{audio_player::state_audios::AudioPlayer, cpu_logger::cpu_time::{get_cpu_time, CpuTimeType}, settings::{get_categ_extens, Settings, SourceSettings}};

use super::{copy_thread::{copy, InData, OutData}, destination::{create_backup_dest_folder, get_destination}, log::{additional_log_files, log_results}, minimal::copy_min, threadpool::ThreadPool};


#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum BackupOutcome {
    Success,
    SomeErrors,
    DestNotFound,
    SourceNotFound,
    StorageFull(String),
    FatalError(String),
}

impl BackupOutcome {
    pub fn is_error(&self) -> Option<String> {
        match &self {
            Self::FatalError(err) => Some(err.clone()),
            _ => None,
        }
    }

    fn update(&mut self, new: &BackupOutcome) {
        match self {
            BackupOutcome::Success => {
                match new {
                    BackupOutcome::SourceNotFound => *self = BackupOutcome::SomeErrors,
                    BackupOutcome::StorageFull(_s) => *self = BackupOutcome::StorageFull("".to_string()),
                    _ => *self = new.clone(),
                }
            },
            BackupOutcome::SomeErrors => {
                match new {
                    BackupOutcome::FatalError(s) => *self = BackupOutcome::FatalError(s.to_string()),
                    // since may happen in many threads do not save path in overall outcome
                    BackupOutcome::StorageFull(_s) => *self = BackupOutcome::StorageFull("".to_string()),
                    _ => (),
                }
            }
            _ => (),
        }
    }

    pub fn is_storage_full(&self) -> bool {
        match self {
            BackupOutcome::StorageFull(_) => true,
            _ => false,
        }
    }

    pub fn is_dest_not_found(&self) -> bool {
        match self {
            BackupOutcome::DestNotFound => true,
            _ => false,
        }
    }
}

impl From<String> for BackupOutcome {
    fn from(value: String) -> Self {
        serde_json::from_str(&value)
            .expect("Error in json->string conversion of backup process output")
    }
}

impl ToString for BackupOutcome {
    fn to_string(&self) -> String {
        serde_json::to_string(&self)
            .expect("Error in string->json conversion of backup process output")
    }
}


pub fn run_backup_process() -> Result<(),()> {
    #[cfg(target_os = "windows")]
    let child = Command::new(env::current_exe().unwrap())
        .arg("--backup")
        .output()
        .expect("Couldn't start backup process");

    #[cfg(target_os = "linux")]
    let child = Command::new("sudo")
        .args([env::current_exe().unwrap().to_str().unwrap(), "--backup"])
        .output()
        .expect("Couldn't start backup process");

    if child.status.success() {
        println!(
            "Backup executed by child process. Output: \n{}",
            String::from_utf8(child.stdout.clone()).unwrap().trim()
        );
        Ok(())
    } else {
        println!(
            "Backup executed by child process. ERROR: \n{}",
            String::from_utf8(child.stderr.clone()).unwrap().trim()
        );
        Err(())
    }
}


pub fn backup(prog_ch_tx: Sender<(String, BackupOutcome)>, close_tx: Sender<()>) -> BackupOutcome {
    // load settings from file
    let settings = Settings::load();
    let src_cnt = settings.sources.len();

    if src_cnt == 0 {
        return BackupOutcome::FatalError(String::from("No sources added."));
    }

    let minimal_flag = settings.minimal;
    
    // try to get the destination
    let mut dest = match get_destination(&settings, None, prog_ch_tx.clone()) {
        Some(path) => path,
        None => {
            close_tx.send(()).unwrap();
            return BackupOutcome::FatalError(String::from("No destination drive."));
        }
    };
    
    // set threadpool flag
    let threadpool_flag = if src_cnt == 1 { false } else { settings.threadpool };

    // create input vector
    let mut in_vec = Vec::new();
    let mut id = 1;
    for source in &settings.sources {
        in_vec.push((id, source, None));
        id += 1;
    }

    // loop till backup is completed
    let mut outcome = BackupOutcome::Success;
    let mut end = false;
    while ! end {
        
        // execute backup
        outcome = BackupOutcome::Success;
        let curr_dest = create_backup_dest_folder(dest.clone(), "_Emergency_Backup_");
        
        let (
            mut out_vec,
            out_outcome,
            dur,
            threadpool_cnts,
            workers_times,
        ) = {
            if threadpool_flag {
                backup_func_threadpool(curr_dest.clone(), &in_vec, prog_ch_tx.clone(), minimal_flag)
            } else {
                backup_func_single(curr_dest.clone(), &in_vec, prog_ch_tx.clone(), minimal_flag)
            }
        };

        outcome.update(&out_outcome);

        out_vec.sort_by_key(|elem| elem.id);

        // print log
        let mut res = log_results(&curr_dest, &out_vec, &settings.sources, threadpool_cnts, dur, outcome.clone(), &workers_times, threadpool_flag, minimal_flag);
        if res.is_ok() && ! minimal_flag {
            res = additional_log_files(&out_vec);
        }

        // if outcome storage full, no-sense signal also error in log priting
        if res.is_err() && ! out_outcome.is_storage_full() {
            // audio error writing log
            AudioPlayer::new().log_error_audio(settings.language)
        }

        // backup completed, or ask another drive to complete it
        if ! outcome.is_storage_full() {
            end = true;
        }
        else {
            // display on window that storage is full
            prog_ch_tx.clone().send((String::new(), BackupOutcome::StorageFull(String::new()))).unwrap();

            // try to get new destination
            let prev_dest = dest;
            dest = match get_destination(&settings, Some(prev_dest), prog_ch_tx.clone()) {
                Some(path) => path,
                None => {
                    close_tx.send(()).unwrap();
                    return BackupOutcome::FatalError(String::new());
                }
            };

            // print log of previous backup on new destination
            let old_log_dest = create_backup_dest_folder(dest.clone(), "_Emergency_Backup_prev_dest_log_");
            
            // change dest to correctly log additional files in Source_# folders
            out_vec.iter_mut().for_each(|out_data| {
                let mut new_dest = old_log_dest.clone();
                new_dest.push(format!("Source_{}", out_data.id));
                out_data.dest_path = new_dest;
            });

            let mut res = log_results(&old_log_dest, &out_vec, &settings.sources, threadpool_cnts, dur, outcome.clone(), &workers_times, threadpool_flag, minimal_flag);
            if res.is_ok() && ! minimal_flag {
                res = additional_log_files(&out_vec);
            }
            if res.is_err() {
                // audio error writing log
                AudioPlayer::new().log_error_audio(settings.language)
            }

            // modify input vector
            for out_data in &out_vec {
                let id = out_data.id;

                match &out_data.outcome {
                    BackupOutcome::StorageFull(path) => {
                        // modify start point for next drive
                        in_vec.iter_mut()
                            .filter(|elem| elem.0 == id)
                            .for_each(|elem| elem.2 = Some(PathBuf::from(path.clone())));
                    },
                    _ => in_vec.retain(|elem| elem.0 != id),
                }
            }
        }
    }

    outcome
}


#[rustfmt::skip]
fn backup_func_threadpool(
    dest: PathBuf,
    in_vec: &Vec<(usize, &SourceSettings, Option<PathBuf>)>,
    prog_ch_tx: Sender<(String, BackupOutcome)>,
    minimal_flag: bool,
) ->
(
    Vec<OutData>,
    BackupOutcome,
    (f64, f64),
    (usize, usize),
    Vec<(f64, f64)>,
)
{
    // backup time
    let before = Instant::now();

    // process CPU time
    let before_cpu = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN);

    // extension structures
    let cat_ext = get_categ_extens();
    let mut ext_cat: HashMap<String, String> = HashMap::new();
    
    for (category, exts) in &cat_ext {
        for ext in exts {
            ext_cat.insert(ext.clone(), category.clone());
        }
    }
    let ext_cat = Arc::new(ext_cat);

    // get number of CPUs for threadpool
    let cpu_cnt = {
        let s = System::new_with_specifics(
            RefreshKind::new().with_cpu(CpuRefreshKind::everything()),
        );
        s.cpus().len()
    };

    // thread count
    let thread_cnt = {
        if in_vec.len() < cpu_cnt { in_vec.len() }
        else { cpu_cnt }
    };

    // initialize threadpool
    let mut threadpool = ThreadPool::new(thread_cnt);
    
    // initialize variables
    let mut outcome = BackupOutcome::Success;

    // send destination to window
    prog_ch_tx.send((dest.to_string_lossy().to_string(), outcome.clone())).unwrap();

    // for each source assign backup to threadpool
    for (id, source, start_point) in in_vec {
        let source_path = PathBuf::from(&source.source_path);
        
        // filter structures
        let mut wanted_ext: HashSet<String> = HashSet::new();
        let mut unwanted_ext: HashSet<String> = HashSet::new();
        let mut unwanted_paths: HashSet<PathBuf> = HashSet::new();

        // populate wanted and unwanted extension structure
        if source.categories.contains(&"ALL".to_string()) {
            let _ = wanted_ext.insert("ALL".to_string());
        }
        else {
            for cat in &source.categories {
                cat_ext.get(cat).unwrap().iter().for_each(
                    |ext| { let _ = wanted_ext.insert(ext.clone()); }
                );
            }
        }
        source.required_ext.iter().for_each(|ext| { let _ = wanted_ext.insert(ext.clone()); });
        source.excluded_ext.iter().for_each(|ext| { let _ = unwanted_ext.insert(ext.clone()); });

        // populate unwanted paths
        for path in &source.unwanted_paths {
            // remove '/' and/or '\' at the start and/or end of the path
            let trimmed_path = path.trim_matches(|c| c == '\\' || c == '/').to_string();
            let _ = unwanted_paths.insert(PathBuf::from(trimmed_path));
        }

        // current destination
        let mut curr_dest = dest.clone();
        curr_dest.push(format!("Source_{}", id));
        match fs::create_dir(curr_dest.clone()) {
            Ok(_) => (),
            Err(e) => match e.kind() {
                std::io::ErrorKind::AlreadyExists => (),
                _ => panic!("Error creating folder in destination drive.")
            }
        };

        // set user permissions
        if let Ok(metadata) = fs::metadata(env::current_dir().unwrap()) {
           let _ = fs::set_permissions(curr_dest.clone(), metadata.permissions());
        }

        // select function
        let func = if minimal_flag { copy_min } else { copy };

        // assign copy to threadpool
        threadpool.execute(
            Box::new(func),
            InData {
                id: *id,
                source_path: source_path.clone(),
                dest_path: curr_dest.clone(),
                ext_cat: Arc::clone(&ext_cat),
                wanted_ext,
                unwanted_ext,
                unwanted_paths,
                start_point: start_point.clone(),
            }
        );
    }

    // signal all jobs assigned
    threadpool.teminate();

    // create vector of outputs
    let mut out_vec: Vec<OutData> = Vec::new();

    // create vector for worker times
    let mut workers_times: Vec<(f64, f64)> = Vec::with_capacity(thread_cnt);
    for _i in 0..thread_cnt { workers_times.push((0.0, 0.0)); }

    // get result from threadpool
    while let Ok((out_data, worker_id)) = threadpool.output_channel.recv() {

        // update outcome
        outcome.update(&out_data.outcome);
        debug_println!("Source #{}: {:?} -> overall: {:?}", &out_data.id, &out_data.outcome, outcome);

        if !out_data.outcome.is_storage_full() {
            // send message to progress window
            let msg = format!("{} (#{})", out_data.source_path.to_string_lossy().clone(), out_data.id);
            prog_ch_tx.send((msg, out_data.outcome.clone())).unwrap();
        }

        // update worker times
        workers_times[worker_id].0 += out_data.dur.0;
        workers_times[worker_id].1 += out_data.dur.1;
       
        // place in vector
        out_vec.push(out_data);
    }

    // completely stop threadpool
    threadpool.stop();

    // CPU time in seconds
    let dur_cpu = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN) - before_cpu;

    // duration of backup in seconds
    let dur = Instant::now().duration_since(before).as_secs_f64();
    
    (out_vec, outcome, (dur, dur_cpu), (thread_cnt, cpu_cnt), workers_times)
}


#[rustfmt::skip]
fn backup_func_single(
    dest: PathBuf,
    in_vec: &Vec<(usize, &SourceSettings, Option<PathBuf>)>,
    prog_ch_tx: Sender<(String, BackupOutcome)>,
    minimal_flag: bool,
) ->
(
    Vec<OutData>,
    BackupOutcome,
    (f64, f64),
    (usize, usize),
    Vec<(f64, f64)>,
)
{
    // backup time
    let before = Instant::now();

    // process CPU time
    let before_cpu = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN);

    // extension structures
    let cat_ext = get_categ_extens();
    let mut ext_cat: HashMap<String, String> = HashMap::new();
    
    for (category, exts) in &cat_ext {
        for ext in exts {
            ext_cat.insert(ext.clone(), category.clone());
        }
    }
    let ext_cat = Arc::new(ext_cat);
    
    // initialize variables
    let mut outcome = BackupOutcome::Success;
    let mut out_vec: Vec<OutData> = Vec::new();
    let mut workers_times = Vec::new();
    workers_times.push((0.0, 0.0));

    // send destination to window
    prog_ch_tx.send((dest.to_string_lossy().to_string(), outcome.clone())).unwrap();

    // for each source perform backup
    for (id, source, start_point) in in_vec {
        let source_path = PathBuf::from(&source.source_path);
        
        // filter structures
        let mut wanted_ext: HashSet<String> = HashSet::new();
        let mut unwanted_ext: HashSet<String> = HashSet::new();
        let mut unwanted_paths: HashSet<PathBuf> = HashSet::new();

        // populate wanted and unwanted extension structure
        if source.categories.contains(&"ALL".to_string()) {
            let _ = wanted_ext.insert("ALL".to_string());
        }
        else {
            for cat in &source.categories {
                cat_ext.get(cat).unwrap().iter().for_each(
                    |ext| { let _ = wanted_ext.insert(ext.clone()); }
                );
            }
        }
        source.required_ext.iter().for_each(|ext| { let _ = wanted_ext.insert(ext.clone()); });
        source.excluded_ext.iter().for_each(|ext| { let _ = unwanted_ext.insert(ext.clone()); });

        // populate unwanted paths
        for path in &source.unwanted_paths {
            // remove '/' and/or '\' at the start and/or end of the path
            let trimmed_path = path.trim_matches(|c| c == '\\' || c == '/').to_string();
            let _ = unwanted_paths.insert(PathBuf::from(trimmed_path));
        }

        // current destination
        let mut curr_dest = dest.clone();
        curr_dest.push(format!("Source_{}", id));
        match fs::create_dir(curr_dest.clone()) {
            Ok(_) => (),
            Err(e) => match e.kind() {
                std::io::ErrorKind::AlreadyExists => (),
                _ => panic!("Error creating folder in destination drive.")
            }
        };

        // set user permissions
        if let Ok(metadata) = fs::metadata(env::current_dir().unwrap()) {
            let _ = fs::set_permissions(curr_dest.clone(), metadata.permissions());
        }

        // perform copy
        let in_data = InData {
            id: *id,
            source_path: source_path.clone(),
            dest_path: curr_dest.clone(),
            ext_cat: Arc::clone(&ext_cat),
            wanted_ext,
            unwanted_ext,
            unwanted_paths,
            start_point: start_point.clone(),
        };

        let out_data = if minimal_flag { copy_min(in_data) } else { copy(in_data) };

        // update outcome
        outcome.update(&out_data.outcome);
        debug_println!("Source #{}: {:?} -> overall: {:?}", &out_data.id, &out_data.outcome, outcome);

        if !out_data.outcome.is_storage_full() {
            // send message to progress window
            let msg = format!("{} (#{})", out_data.source_path.to_string_lossy().clone(), out_data.id);
            prog_ch_tx.send((msg, out_data.outcome.clone())).unwrap();
        }

        // update worker times
        workers_times[0].0 += out_data.dur.0;
        workers_times[0].1 += out_data.dur.1;
       
        // place in vector
        out_vec.push(out_data);
    }

    // CPU time in seconds
    let dur_cpu = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN) - before_cpu;

    // duration of backup in seconds
    let dur = Instant::now().duration_since(before).as_secs_f64();
    
    (out_vec, outcome, (dur, dur_cpu), (1, 0), workers_times)
}