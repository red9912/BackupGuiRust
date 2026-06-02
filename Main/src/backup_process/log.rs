use std::{env, fs::{self, File, OpenOptions}, io::{self, Write}, path::PathBuf};

use chrono::Local;

use crate::settings::SourceSettings;

use super::{backup::BackupOutcome, copy_thread::{OutData, PathOutcome, PathType}};


pub fn log_results(
    dest: &PathBuf,
    out_vec: &Vec<OutData>,
    src_vec: &Vec<SourceSettings>,
    threadpool_cnts: (usize, usize),
    dur: (f64, f64),
    outcome: BackupOutcome,
    workers_times: &Vec<(f64, f64)>,
    threadpool_flag: bool,
    minimal_flag: bool,
) -> io::Result<()>
{
    let src_processed = out_vec.len();
    let src_cnt = src_vec.len();

    let file_name = if minimal_flag { "minimal_backup_log.txt" } else { "backup_log.txt" };

    // log file
    let mut log_file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dest.join(file_name)) ?;

    // set user permissions
    if let Ok(metadata) = fs::metadata(env::current_dir().unwrap()) {
        let _ = fs::set_permissions(dest.join(file_name), metadata.permissions());
    }

    // threadpool info
    let threadpool_info = {
        if threadpool_flag { format!("Threadpool: {} thread(s) created ({} CPU(s) detected)", threadpool_cnts.0, threadpool_cnts.1) }
        else { format!("Threadpool disabled, single thread backup") }
    };

    // log header
    log_file.write_all(format!("{0:#^80}\n#{0:^78}#\n#{1:^78}#\n#{0:^78}#\n{0:#^80}\n", "", "EMERGENCY BACKUP").as_bytes()) ?;

    log_file.write_all(format!(
        "\nCompleted: {}\nSources: {} processed, out of {} specified\n{}\n",
        Local::now().to_rfc2822(), src_processed, src_cnt, threadpool_info
    ).as_bytes()) ?;
    
    // statistics
    let totals = compute_totals(out_vec);
    log_file.write_all(format!(
        "\nStatistics: {} copied, {} files, {} directories\nTotal time: {}\nCPU time: {}\nAverage transfer rate: {}\n",
        format_size(totals.0), totals.1, totals.2, format_time(dur.0), format_time(dur.1), format_transf_rate(totals.0, dur.0)
    ).as_bytes()) ?;

    match outcome {
        BackupOutcome::Success => 
        log_file.write_all(format!("\nOverall, backup completed successfully!\n").as_bytes()) ?,
        BackupOutcome::SomeErrors => 
        log_file.write_all(format!("\nOverall, backup completed with some errors\n").as_bytes()) ?,
        _ => (),    // in other cases no log file
    }

    log_file.write_all("\n\n\nProvided by: FedericoMorro, RedbHarry, manarrre, RedonKarakaci (GitHub)\n".as_bytes()) ?;

    if minimal_flag {
        
        // print only errors (other data is not available)
        let mut error_found = false;
        for out_data in out_vec {
            if out_data.error_log.len() > 0 {
                if ! error_found {
                    log_file.write_all(format!("\n\n\n\n{0:#^80}\n\n{1:^80}\n", "", "ERRORS").as_bytes()) ?;
                    error_found = true;
                } 
                log_file.write_all(format!("\n\nErrors in Source_{}:\n", out_data.id).as_bytes()) ?;
            }

            // print error log sorted
            let mut err_vec = out_data.error_log.iter().collect::<Vec<_>>();
            err_vec.sort_by_key(|&(key, _value)| key);

            for &(dir, err_vec) in err_vec.iter() {
                log_file.write_all(format!("\nErrors in directory {}:\n", dir).as_bytes()) ?;
                for err_msg in err_vec.iter() {
                    log_file.write_all(format!("  - {}\n", err_msg).as_bytes()) ?;
                }
            }
        }

        return Ok(())
    }

    // additional details
    log_file.write_all(format!("\n\n\n\n{1:#^80}\n#{0:^78}#\n{1:#^80}\n\n", "ADDITIONAL DETAILS", "").as_bytes()) ?;

    if threadpool_flag {
        // total time and CPU time for each worker
        log_file.write_all(format!(
            "\n{0: ^42}\n{4:-^42}\n{1: ^12} | {2: ^12} | {3: ^12}\n{4:-^42}\n", "Threadpool Workers Times", "WORKER #", "TOT TIME", "CPU TIME",""
        ).as_bytes()) ?;
        for (id, dur) in workers_times.iter().enumerate() {
            log_file.write_all(format!(
                "{0: ^12} | {1: >12} | {2: >12}\n", id, format_time(dur.0), format_time(dur.1)
            ).as_bytes()) ?;
        }
    }
    else {
        log_file.write_all(
            format!("\n{1: ^27}\n{0:-^27}\n{2: ^12} | {3: ^12}\n{0:-^27}\n{4: >12} | {5: >12}\n",
            "", "Copy Function Times", "TOT TIME", "CPU TIME", format_time(workers_times[0].0), format_time(workers_times[0].1)
        ).as_bytes()) ?;
    }

    // for each source print backup info
    for out_data in out_vec {
        // print result in main log file
        print_result(&mut log_file, &out_data, &src_vec[out_data.id - 1]) ?;
    }

    Ok(())
}


fn print_result(
    log_file: &mut File,
    out_data: &OutData,
    src_sett: &SourceSettings,
) -> io::Result<()>
{
    // print results on log
    log_file.write_all(format!(
        "\n\n{:#^80}\n\n\nSource #{}: {}\nDestination: {}\n",
        "", out_data.id, out_data.source_path.to_string_lossy(), out_data.dest_path.to_string_lossy()
    ).as_bytes()) ?;

    // print settings
    log_file.write_all(format!(
        "\nCategories required: {}\nRequired extensions: {}\nExcluded extensions: {}\nUnwanted paths: {}\n",
        format_vector(&src_sett.categories), format_vector(&src_sett.required_ext),
        format_vector(&src_sett.excluded_ext), format_vector(&src_sett.unwanted_paths)
    ).as_bytes()) ?;

    // print copied bytes for each extension and the total
    let mut total_files: u64 = 0;
    let mut total_bytes: u64 = 0;

    if out_data.cat_ext_cnts.len() > 0 {
        log_file.write_all(format!(
            "\n{0: ^42}\n{4:-^42}\n{1: ^12} | {2: ^12} | {3: ^12}\n{4:-^42}\n", "Files Statistics", "EXTENSION", "FILE CNT", "SIZE", ""
        ).as_bytes()) ?;

        // sort by category
        let mut cat_vec = out_data.cat_ext_cnts.iter().collect::<Vec<_>>();
        cat_vec.sort_by_key(|&(key, _value)| key);

        // place "No category" at the end (if present)
        let cat_vec_len = cat_vec.len();
        let pos = cat_vec.iter().position(|cat| *cat.0 == "No category".to_string());
        match pos {
            Some(ind) => cat_vec.swap(ind, cat_vec_len - 1),
            None => (), 
        }

        for &(cat, ext_map) in cat_vec.iter() {
            log_file.write_all(format!("{0: ^42}\n", format!("<< {} >>", cat)).as_bytes()) ?;

            // sort by extension
            let mut ext_vec = ext_map.iter().collect::<Vec<_>>();
            ext_vec.sort_by_key(|&(key, _value)| key);

            for &(ext, (file_cnt, byte_cnt)) in ext_vec.iter() {
                total_files += *file_cnt;
                total_bytes += *byte_cnt;
                log_file.write_all(format!("{0: <12} | {1: >12} | {2: >12}\n", ext, *file_cnt, format_size(*byte_cnt)).as_bytes()) ?;
            }

            log_file.write_all(format!("{0:-^42}\n", "").as_bytes()) ?;
        }

        log_file.write_all(format!(
            "{0: ^12} | {1: >12} | {2: >12}\n","TOTAL", total_files, format_size(total_bytes)
        ).as_bytes()) ?;
        log_file.write_all(format!(
            "\n{0: ^12} | {1: >12} | {2: >12}\n","SKIPPED", out_data.skipped.0, format_size(out_data.skipped.1)
        ).as_bytes()) ?;
        log_file.write_all(format!(
            "\nDirectories created: {} (Skipped: {})\nTotal time: {}\nCPU time: {}\nAverage transfer rate: {}\n",
            out_data.dirs_cnt, out_data.skipped.2, format_time(out_data.dur.0), format_time(out_data.dur.1), format_transf_rate(total_bytes, out_data.dur.0)
        ).as_bytes()) ?;
    }

    // print error log sorted
    let mut err_vec = out_data.error_log.iter().collect::<Vec<_>>();
    err_vec.sort_by_key(|&(key, _value)| key);

    for &(dir, err_vec) in err_vec.iter() {
        log_file.write_all(format!("\nErrors in directory {}:\n", dir).as_bytes()) ?;
        for err_msg in err_vec.iter() {
            log_file.write_all(format!("  - {}\n", err_msg).as_bytes()) ?;
        }
    }

    match &out_data.outcome {
        BackupOutcome::Success =>
            log_file.write_all(format!("\nBackup completed successfully!\n").as_bytes()) ?,
        BackupOutcome::SomeErrors =>
            log_file.write_all(format!("\nBackup completed with some errors\n").as_bytes()) ?,
        BackupOutcome::SourceNotFound =>
            log_file.write_all(format!("\nBackup not done, source specified not found!\n").as_bytes()) ?,
        BackupOutcome::StorageFull(path) =>
            log_file.write_all(format!("\nBackup not completed, destination storage full\nStopped at: {}\n", path).as_bytes()) ?,
        _ => (),
    }

    Ok(())
}


fn compute_totals(out_vec: &Vec<OutData>) -> (u64, u64, u64) {
    let mut totals = (0u64, 0u64, 0u64);

    for out_data in out_vec {
        for ext_cnts in &out_data.cat_ext_cnts {
            for cnts in ext_cnts.1 {
                totals.0 += cnts.1.1;
                totals.1 += cnts.1.0;
            }
        }
        totals.2 += out_data.dirs_cnt;
    }

    totals
}


pub fn additional_log_files(out_vec: &Vec<OutData>) -> io::Result<()> {
    for out_data in out_vec {
        // if empty skip
        if out_data.paths_to_process.len() == 0 {
            continue;
        }

        // create directory if it doesn't exists
        if ! out_data.dest_path.exists() {
            fs::create_dir_all(&out_data.dest_path) ?;
        }

        // print additional log file of each directory
        print_paths_log(&out_data.dest_path, &out_data.paths_to_process) ?;
    }

    Ok(())
}

fn print_paths_log(dest_dir: &PathBuf, paths_log: &Vec<(PathBuf, PathBuf, PathOutcome, PathType)>) -> io::Result<()> {
    let dest = dest_dir.join("_backup_paths_log.json");

    // log file
    let mut log_file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dest.clone()) ?;

    // set user permissions
    if let Ok(metadata) = fs::metadata(env::current_dir().unwrap()) {
        let _ = fs::set_permissions(dest, metadata.permissions());
    }

    // convert to json
    let json_string = serde_json::to_string_pretty(&paths_log) ?;

    log_file.write_all(json_string.as_bytes()) ?;

    Ok(())
}


fn format_time(dur: f64) -> String {
    if dur >= 3_600.0 {
        let hours = (dur / 3_600.0) as u32;
        let minutes = ((dur % 3_600.0) / 60.0) as u32;
        let seconds = dur % 60.0;
        format!("{hours}h {minutes}m {seconds:.6}s")
    } else if dur >= 60.0 {
        let minutes = (dur / 60.0) as u32;
        let seconds = dur % 60.0;
        format!("{minutes}m {seconds:.6}s")
    } else {
        format!("{dur:.6}s")
    }
}

fn format_size(size: u64) -> String {
    let units = ["B ", "KB", "MB", "GB", "TB", "PB", "EB"];

    let mut sz = size as f64;
    let mut div = 0;

    // ! compliant with current OSes standards, not with course theory
    while sz / 1000.0 > 1.0 && div < units.len() - 1 {
        sz /= 1000.0;
        div += 1;
    }
    
    format!("{sz:.2} {}", units[div])
}

fn format_transf_rate(size: u64, dur: f64) -> String {
    // convert dur in ms for numerical cancellation
    let dur_ms = dur * 1_000_000.0;
    
    if dur_ms == 0.0 {
        return "NAN".to_string()
    }

    // calculate transfer rate
    let transf_rate = size as f64 / dur_ms;
    let transf_rate = transf_rate * 1_000_000.0;

    format_size(transf_rate as u64) + "/s"    
}

fn format_vector(vec: &Vec<String>) -> String {
    let len = vec.len();
    let mut out = String::new();

    if len == 0 {
        out.push('-');
        return out;
    }

    for i in 0..(len - 1) {
        out.push_str(format!("{}, ", vec[i]).as_str());
    }
    out.push_str(vec[len - 1].as_str());

    out
}