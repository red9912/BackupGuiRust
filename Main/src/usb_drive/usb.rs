

#[allow(unused)]
pub struct RemovableDisk {
    name: String,
    path: String,
    free_space: u64,
    total_space: u64,
}

#[allow(unused)]
impl RemovableDisk {
    fn new(name: String, path: String, free_space: u64, total_space: u64) -> Self {
        RemovableDisk {
            name,
            path,
            free_space,
            total_space,
        }
    }

    // could be useful to show user the pair name - path
    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    pub fn get_path(&self) -> String {
        self.path.clone()
    }

    pub fn get_free_space(&self) -> u64 {
        self.free_space
    }

    pub fn get_total_space(&self) -> u64 {
        self.total_space
    }
}

// get the removable drives currently plugged in
pub fn removable_usb_drives() -> Vec<RemovableDisk> {

    #[cfg(target_os = "windows")]
    {
        let res = removable_usb_drives_windows();
        if let Some(rem_disks) = res {
            return rem_disks;
        }
    }

    use sysinfo::{Disks, System};

    let mut sys = System::new_all();
    sys.refresh_all();

    let mut removable_disks: Vec<RemovableDisk> = Vec::new();
    let disks = Disks::new_with_refreshed_list();

    for disk in &disks {
        if disk.is_removable() {
            let rem_disk = RemovableDisk::new(
                disk.name().to_string_lossy().to_string(),
                disk.mount_point().to_string_lossy().to_string(),
                disk.available_space(),
                disk.total_space(),
            );
            removable_disks.push(rem_disk);
        }
    }

    removable_disks
}

#[cfg(target_os="windows")]
fn removable_usb_drives_windows() -> Option<Vec<RemovableDisk>> {
    use winapi::um::winbase::CREATE_NO_WINDOW;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use std::str;


    // Pwershell script to get USB storage devices, including fixed ones
    let ps_script = r#"
    Get-Partition | ForEach-Object {
        $disk = Get-Disk -Number $_.DiskNumber
        if ($disk.BusType -eq 'USB') {
            $volume = Get-Volume -DriveLetter $_.DriveLetter
            $label = $volume.FileSystemLabel
            $driveLetter = $volume.DriveLetter
            $freeSpace = $volume.SizeRemaining
            $totalSize = $volume.Size
            Write-Output "$label,$driveLetter,$freeSpace,$totalSize"
        }
    }
    "#;

    // Execute
    let output = Command::new("powershell")
        .arg("-Command")
        .arg(ps_script)
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if output.is_err() { return None; }
    let output = output.unwrap();

    let mut removable_disks: Vec<RemovableDisk> = Vec::new();

    // Get output string
    let stdout = str::from_utf8(&output.stdout);

    if stdout.is_err() { return None; }
    let stdout = stdout.unwrap();

    // One USB drive for each line
    for line in stdout.lines() {
        // Split each line into values: (Name, Drive letter, Free space, Total space)
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() == 4 {
            let label = parts[0].to_string();
            let drive_letter = parts[1].to_string()+":\\";
            let free_space = parts[2].parse::<u64>();
            let total_space = parts[3].parse::<u64>();

            if free_space.is_err() || total_space.is_err() {
                return None;
            }
            let free_space = free_space.unwrap();
            let total_space = total_space.unwrap();

            removable_disks.push(RemovableDisk::new(label, drive_letter, free_space, total_space));
        } else {
            return None;
        }
    }

    if removable_disks.is_empty() {
        return None;
    }
    
    Some(removable_disks)
}

// get a default drive if there's any plugged in
pub fn default_drive() -> Option<RemovableDisk> {
    let removable_disks = removable_usb_drives();
    // if there's (one or) more, get the one with the highest amount of free space
    if removable_disks.len() >= 1 {
        Some(removable_disks.into_iter().max_by_key(|d| d.free_space).unwrap())
    // no removable drives found
    } else {
        None
    }
}


#[allow(unused)]
pub fn get_drive(path: &String) -> Option<RemovableDisk> {
    removable_usb_drives().into_iter()
        .filter(|drive| drive.get_path() == *path)
        .nth(0)
}