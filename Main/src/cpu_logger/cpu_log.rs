use std::{f64::NAN, fs::OpenOptions, io::Write, path::Path, process, thread::{self, JoinHandle}, time::Duration};
use chrono::Local;
use debug_print::debug_println;
use sysinfo::{Pid, System};

use super::cpu_time::{get_cpu_time, CpuTimeType};


pub fn cpu_usage_logger(file_path: &'static str, log_interv_secs: u64) -> JoinHandle<()> {
    thread::spawn(move || {
        cpu_usage_logger_func(file_path, log_interv_secs);
    })
}

fn cpu_usage_logger_func(file_path: &str, log_interv_secs: u64) {
    // CPU load detection
    let pid = Pid::from_u32(process::id());
    let mut sys = System::new_all();

    // call it the first time as documentation suggests
    sys.refresh_process(pid);
    let _ = sys.process(pid).unwrap().cpu_usage();

    // init time
    let mut prev = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN);

    // log negative cpu usage value to signal program init
    log_event(file_path, -1.0, -1.0);

    // log cpu usage every defined interval
    loop {
        thread::sleep(Duration::from_secs(log_interv_secs));

        let now = get_cpu_time(CpuTimeType::Process).unwrap_or(NAN);
        let cpu_time = now - prev;
        prev = now;

        sys.refresh_process(pid);

        if let Some(process) = sys.process(pid) {
            log_event(file_path, process.cpu_usage(), cpu_time);
            debug_println!("CPU usage: {}%", process.cpu_usage());
        } else {
            panic!("Process not found");
        }
    }
}


fn log_event(file_path: &str, cpu_usage: f32, cpu_time: f64) {
    // get current timestamp and date-hour
    let now = Local::now();
    let timestamp = now.timestamp();
    let date_hour = now.to_rfc3339_opts(chrono::SecondsFormat::Secs, false);


    // check if log file exists
    let file_exists = Path::new(file_path).exists();

    // open log file
    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file_path)
        .expect("Error in CPU csv log file handling");

    // if not existent add header line
    if ! file_exists {
        log_file.write_all("Timestamp,Date Hour,CPU usage,CPU time".as_bytes())
            .expect("Error in CPU csv log file header writing");
    }

    // write event to file
    log_file.write_fmt(format_args!("\n{},{},{:07.3}%,{}", timestamp, date_hour, cpu_usage, format_time(cpu_time)))
        .expect("Error in CPU csv log file writing");
}


fn format_time(dur: f64) -> String {
    if dur >= 60.0 {
        let minutes = (dur / 60.0) as u32;
        let seconds = dur % 60.0;
        format!("{minutes}:{seconds:09.6}")
    } else {
        format!("00:{dur:09.6}")
    }
}