use std::{env, process::{exit, Command, Stdio}};
use crate::settings::Settings;

#[cfg(target_os = "linux")]
use debug_print::debug_println;


enum Op {
    Install,
    Uninstall,
}


pub fn install() {
    // enable startup launch
    enable_startup_launch();

    // run GUI
    #[cfg(target_os = "windows")]
    const GUI_EXEC_NAME: &str = "emergency-backup.exe";
    #[cfg(target_os = "linux")]
    const GUI_EXEC_NAME: &str = "emergency-backup";

    Command::new(env::current_dir().unwrap().join(GUI_EXEC_NAME))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
}

#[cfg(target_os = "windows")]
pub fn enable_startup_launch() {
    execute(Op::Install);
}

#[cfg(target_os = "windows")]
pub fn disable_startup_autolaunch() -> String {
    execute(Op::Uninstall);
    String::new()
}

#[cfg(target_os = "windows")]
fn execute(operation: Op) {
    use std::os::windows::process::CommandExt;
    use winapi::um::winbase::CREATE_NO_WINDOW;

    // Check if task already exists
    let output = Command::new("cmd")
        .args(&["/C", "schtasks", "/query", "/tn", "emergency-backup"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .expect("Failed to check for task.");
    if output.status.success() {
        match operation {
            Op::Install => println!("Task already existing."),
            Op::Uninstall => delete_task_command(),
        }
    } else {
        match operation {
            Op::Install => create_task_command(),
            Op::Uninstall => println!("Task doesn't exist."),
        }
    }
}

#[cfg(target_os = "windows")]
fn create_task_command() {
    use std::{os::windows::process::CommandExt, path::PathBuf};
    use mslnk::ShellLink;
    use winapi::um::winbase::CREATE_NO_WINDOW;
    use crate::window_spawner::window;


    let exe_path = String::from(env::current_exe().unwrap().to_str().unwrap());
    // Create new task, need admin privileges
    let output = Command::new("cmd")
        .args(&[
            "/C",
            "schtasks",
            "/create",
            "/tn",
            "emergency-backup",
            "/tr",
            &(exe_path+" --run"),
            "/sc",
            "onlogon",
            "/rl",
            "highest",
            "/f",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .expect("Failed to execute batch script");

    if output.status.success() {
        Settings::create();

        // create desktop and startmenu links
        let target = env::current_dir().unwrap().join("emergency-backup.exe");
        let desktop_lnk = PathBuf::from(env::var("USERPROFILE").unwrap()).join("Desktop\\emergency-backup.lnk");
        let startup_lnk = PathBuf::from(env::var("APPDATA").unwrap()).join("Microsoft\\Windows\\Start Menu\\Programs\\emergency-backup.lnk");
        let sc = ShellLink::new(target.clone()).unwrap();
        sc.create_lnk(desktop_lnk).unwrap();
        sc.create_lnk(startup_lnk).unwrap();

        Command::new(env::current_exe().unwrap()).arg("--run").spawn().unwrap();

        println!("Task scheduled successfully.");
    } else {
        window::error_window(String::from("Run the program as administrator."));
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        exit(1);
    }
}

#[cfg(target_os = "windows")]
fn delete_task_command() {
    use std::{fs, os::windows::process::CommandExt, path::PathBuf};
    use winapi::um::winbase::CREATE_NO_WINDOW;
    use crate::window_spawner::window;

    let output = Command::new("cmd")
        .args(&["/C", "schtasks", "/delete", "/tn", "emergency-backup", "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .expect("Failed to execute batch script");
    if output.status.success() {
        println!("Task removed successfully.");
    } else {
        window::error_window(String::from("Run the program as administrator."));
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        exit(1);
    }

    // try to remove links (they can be renamed)
    let desktop_lnk = PathBuf::from(env::var("USERPROFILE").unwrap()).join("Desktop\\emergency-backup.lnk");
    let startup_lnk = PathBuf::from(env::var("APPDATA").unwrap()).join("Microsoft\\Windows\\Start Menu\\Programs\\emergency-backup.lnk");
    let _ = fs::remove_file(desktop_lnk);
    let _ = fs::remove_file(startup_lnk);
}

#[cfg(target_os = "linux")]
const SUDO_RULE_PATH: &str = "/etc/sudoers.d/emergency-backup_rules";

#[cfg(target_os = "linux")]
pub fn enable_startup_launch() {
    use std::{
        env, fs, io::{self, Write}, path::Path
    };

    use auto_launch::AutoLaunchBuilder;
    use debug_print::debug_println;
    use rpassword::read_password;
    use zeroize::Zeroize;

    // get executable and cwd path
    let current_exe = env::current_exe().unwrap().to_str().unwrap().to_string();
    let working_directory = env::current_dir().unwrap().to_str().unwrap().to_string();

    // create path to sh
    let mut exec_launch_path = working_directory.clone();
    exec_launch_path.push_str("/linux_startup.sh");

    debug_println!(
        "EXE: {}\nCWD: {}\nSTARTUP: {}",
        current_exe,
        working_directory,
        exec_launch_path
    );


    // make possible to run current_exe with sudo without password

    // get username
    let username = String::from_utf8(
        Command::new("whoami")
            .output()
            .expect("Error in getting username")
            .stdout
        )
        .unwrap()
        .trim()
        .to_string();

    // get password from user
    print!("[sudo] password for {}: ", username);
    io::stdout().flush().unwrap();
    let mut password = read_password().expect("Failed to read password");

    // create new sudo rule
    fs::write(
        "./tmp.txt",
        format!("{} ALL=(ALL) NOPASSWD: {}\n", username, current_exe),
    )
    .expect("Error in creating or writing tmp sudo rules file");

    // copy it to sudo folder
    command_with_sudo(
        &mut password,
        &mut vec!["cp", "./tmp.txt", SUDO_RULE_PATH],
        "copying of tmp sudo rules file to /etc/sudoers.d",
        Some(&username),
    );

    // remove temporary file
    Command::new("rm")
        .arg("./tmp.txt")
        .status()
        .expect("Error in removing tmp sudo rules file");


    // write startup sh script
    fs::write(
        exec_launch_path.clone(),
        format!(
            "#!/bin/bash\n\ncd {}\nsudo {} --run\n",
            working_directory,
            current_exe.clone()
        ),
    )
    .expect("Error in creating startup sh script");

    // make bash executable
    Command::new("chmod")
        .args(["+x", exec_launch_path.trim()])
        .spawn()
        .expect("Error making bash script executable");

    // add it to path

    // auto launch
    let auto = AutoLaunchBuilder::new()
        .set_app_name("main_emergency-backup")
        .set_app_path(exec_launch_path.trim())
        .build()
        .expect("Error in creating AutoLaunch object");

    auto.enable().expect("Error in enabling AutoLaunch");


    // create symlink with sudo for bash script
    let symlink_target = Path::new("/usr/local/bin").join("linux_startup.sh");
    command_with_sudo(
        &mut password,
        &mut vec!["ln", "-s", &exec_launch_path, &symlink_target.to_string_lossy().to_string()],
        "creating startup bash symlink",
        None,
    );


    println!("Startup auto-launch setup ended correctly");


    gui_desktop_link(Op::Install, &mut password);

    // create settings
    Settings::create();
    println!("Settings correctly created");


    // run another instance of the program as root
    let mut child = Command::new("sudo")
        .args([
            "-S".to_string(),
            exec_launch_path,
            "&".to_string()     // in background
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Error in running program instance as sudo");

    // write password to child process stdin
    child
        .stdin
        .as_mut()
        .expect("Error in opening child stdin")
        .write_all(password.as_bytes())
        .expect("Error in writing password to child stdin");

    // for safety
    password.zeroize();

    // program will continue running
}

#[cfg(target_os = "linux")]
pub fn disable_startup_autolaunch() -> String {
    use std::{
        env, io::{self, Write}, path::Path
    };

    use rpassword::read_password;


    // get username
    let username = String::from_utf8(
        Command::new("whoami")
            .output()
            .expect("Error in getting username")
            .stdout
        )
        .unwrap()
        .trim()
        .to_string();

    // get password from user
    print!("[sudo] password for {}: ", username);
    io::stdout().flush().unwrap();
    let mut password = read_password().expect("Failed to read password");

    // remove sudo rule from sudo folder
    command_with_sudo(
        &mut password,
        &mut vec!["rm", SUDO_RULE_PATH],
        "removing sudo rule",
        Some(&username),
    );


    // get autostart file path
    #[allow(deprecated)] // home_dir() is deprecated for Windows
    let home_dir = env::home_dir().expect("Impossible to get home directory");
    let mut autostart_path = home_dir.to_str().unwrap().to_string();
    autostart_path.push_str("/.config/autostart/main_emergency-backup.desktop");

    // remove autostart file
    Command::new("rm")
        .arg(autostart_path)
        .status()
        .expect("Error in removing autostart file");


    // remove bash script symlink with sudo
    let symlink_target = Path::new("/usr/local/bin").join("linux_startup.sh");
    command_with_sudo(
        &mut password,
        &mut vec!["rm", &symlink_target.to_string_lossy().to_string()],
        "removing startup bash symlink",
        None,
    );


    gui_desktop_link(Op::Uninstall, &mut password);


    password
}



#[cfg(target_os = "linux")]
fn gui_desktop_link(operation: Op, password: &mut String) {
    use std::{env, fs, path::Path};

    const EXEC_NAME: &str = "emergency-backup";

    // define paths and names
    let exec_dir = env::current_dir().expect("Failed to get current directory");
    let exec_path = exec_dir.join(EXEC_NAME);
    #[allow(deprecated)]        // homedir is deprecated for windows!
    let desktop_entry_dir = env::home_dir().unwrap().join(".local/share/applications");
    let desktop_entry_path = desktop_entry_dir.join(format!("{}.desktop", EXEC_NAME));
    let icon_path = exec_dir.join("icons/icon.png");
    
    let symlink_target = Path::new("/usr/local/bin").join(EXEC_NAME);
    
    match operation {
        Op::Install => {
            // create the .desktop entry content
            let desktop_entry_content = format!(
                "[Desktop Entry]\n\
                Version=1.0\n\
                Name=Emergency Backup\n\
                Exec={exec_path}\n\
                Path={exec_dir}\n\
                Icon={icon}\n\
                Terminal=false\n\
                Type=Application\n
                Categories=Utility;Application;",
                exec_path = exec_path.display(),
                exec_dir = exec_dir.display(),
                icon = icon_path.display(),
            );

            // create the .desktop file
            fs::create_dir_all(&desktop_entry_dir).expect("Failed to create directory for .desktop file");
            fs::write(&desktop_entry_path, desktop_entry_content)
                .expect("Failed to write .desktop file");
            
            // make the .desktop file executable
            Command::new("chmod")
                .arg("+x")
                .arg(&desktop_entry_path)
                .status()
                .expect("Failed to make .desktop file executable");
            debug_println!(
                "Desktop entry created at {}", desktop_entry_path.display()
            );

            println!("Application should now appear in applications list");

            // create symlink
            command_with_sudo(
                password,
                &mut vec!["ln", "-s", &exec_path.to_string_lossy().to_string(), &symlink_target.to_string_lossy().to_string()],
                "creating GUI symlink",
                None,
            );

            println!("Application runnable from terminal as \"{}\"", EXEC_NAME);
        },
        Op::Uninstall => {
            // try to remove created file
            let _ = fs::remove_file(desktop_entry_path);

            // remove symlink
            command_with_sudo(
                password, 
                &mut vec!["rm", &symlink_target.to_string_lossy().to_string()],
                "removing GUI symlink",
                None,
            );
        }
    }
}

#[cfg(target_os = "linux")]
pub fn kill(mut password: String) {
    use std::io::Write;

    use zeroize::Zeroize;
    
    // run another instance of the program as root
    let mut child = Command::new("sudo")
        .args([
            "-S".to_string(),
            env::current_exe().unwrap().to_string_lossy().to_string(),
            "--kill".to_string()
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("Error in running program instance as sudo");

    // write password to child process stdin
    child
        .stdin
        .as_mut()
        .expect("Error in opening child stdin")
        .write_all(password.as_bytes())
        .expect("Error in writing password to child stdin");

    // for safety
    password.zeroize();
}

#[cfg(target_os = "linux")]
fn command_with_sudo(password: &mut String, command: &mut Vec<&str>, oper_name: &str, username: Option<&String>) {
    use std::{io::{Read, Write}, process::Stdio};

    use zeroize::Zeroize;

    let mut args = vec!["-S"];
    args.append(command);

    // create child process, executing command with sudo, asking for password
    let mut child = Command::new("sudo")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect(format!("Error in running child process - {}", oper_name).as_str());

    // write password to child process stdin
    child
        .stdin
        .as_mut()
        .expect("Error in opening child stdin")
        .write_all(password.as_bytes())
        .expect(format!("Error in writing password to child stdin - {}", oper_name).as_str());

    // wait child process to finish
    child.wait()
        .expect(format!("Error in waiting child process - {}", oper_name).as_str());

    // read child stderr
    let mut err_msg = String::new();
    child.stderr.take()
        .expect("Error in taking child stderrrr")
        .read_to_string(&mut err_msg)
        .expect("Error in reading child stderr");

    // first command called will print again sudo password request, if only error is that not print
    if username.is_some() {
        let usr = username.unwrap();
        if err_msg.trim().ends_with(format!("[sudo] password for {}:", usr).as_str()) {
            return;
        }
    }

    // if incorrect passord, exit
    if err_msg.trim().ends_with("sudo: a password is required") || err_msg.trim().ends_with("sudo: 1 incorrect password attempt") {
        println!("\nIncorrect password!\nPlease, try again");
        password.zeroize();
        exit(1);
    }

    print!("{}", err_msg);
}


pub fn terminate_service() {
    use sysinfo::{Pid, System};
    use std::process;

    let cur_pid = Pid::from_u32(process::id());
    let mut system = System::new_all();
    system.refresh_all();


    for (pid, process) in system.processes() {
        if let Some(path) = process.exe() {
            if env::current_exe().unwrap() == path.to_path_buf() && *pid != cur_pid {
                process.kill();
            }
        }
    }
}