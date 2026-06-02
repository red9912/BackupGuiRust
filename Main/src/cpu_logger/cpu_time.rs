use std::io;


pub enum CpuTimeType {
    Process,
    Thread,
}


#[cfg(target_os = "linux")]
pub fn get_cpu_time(t: CpuTimeType) -> io::Result<f64> {
    use std::{fs::File, io::Read};

    let stat_path = match t {
        // process CPU time
        CpuTimeType::Process => "/proc/self/stat".to_string(),
        // thread CPU time
        CpuTimeType::Thread => {
            let tid = unsafe { libc::syscall(libc::SYS_gettid) as u64 };
            format!("/proc/self/task/{}/stat", tid)
        },
    };

    let mut stat_file = File::open(stat_path) ?;
    let mut stat_contents = String::new();
    stat_file.read_to_string(&mut stat_contents) ?;

    let stats: Vec<&str> = stat_contents.split_whitespace().collect();
    let usr_time: u64 = stats[13].parse().unwrap();     // user mode jiffies
    let kern_time: u64 = stats[14].parse().unwrap();    // kernel mode jiffies

    Ok(jiffies_to_duration(usr_time) + jiffies_to_duration(kern_time))
}

#[cfg(target_os = "linux")]
fn jiffies_to_duration(jiffies: u64) -> f64 {
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) as u64 };
    jiffies as f64 / ticks_per_second as f64
}


#[cfg(target_os = "windows")]
extern crate winapi;
#[cfg(target_os = "windows")]
use winapi::shared::minwindef::{DWORD, FILETIME};

#[cfg(target_os = "windows")]
pub fn get_cpu_time(t: CpuTimeType) -> io::Result<f64> {
    use winapi::um::processthreadsapi::{GetCurrentProcess, GetCurrentThread, GetProcessTimes, GetThreadTimes};

    let mut creation_time = FILETIME{ dwHighDateTime: DWORD::default(), dwLowDateTime: DWORD::default()};
    let mut exit_time = FILETIME{ dwHighDateTime: DWORD::default(), dwLowDateTime: DWORD::default()};
    let mut kern_time = FILETIME{ dwHighDateTime: DWORD::default(), dwLowDateTime: DWORD::default()};
    let mut usr_time = FILETIME{ dwHighDateTime: DWORD::default(), dwLowDateTime: DWORD::default()};

    match t {
        // process CPU time
        CpuTimeType::Process => {
            unsafe {
                let process = GetCurrentProcess();
                GetProcessTimes(process, &mut creation_time, &mut exit_time, &mut kern_time, &mut usr_time);
            }
        },
        // thread CPU time
        CpuTimeType::Thread => {
            unsafe {
                let thread = GetCurrentThread();
                GetThreadTimes(thread, &mut creation_time, &mut exit_time, &mut kern_time, &mut usr_time);
            }
        },
    };

    Ok(filetime_to_duration(usr_time) + filetime_to_duration(kern_time))

}

#[cfg(target_os = "windows")]
fn filetime_to_duration(ft: FILETIME) -> f64 {
    let ticks = (ft.dwLowDateTime as u64) | ((ft.dwHighDateTime as u64) << 32);
    ticks as f64 / 10_000_000.0
}