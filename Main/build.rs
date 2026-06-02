
fn main() -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        extern crate winresource;
        
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons\\icon.ico")
        .set_output_directory(".")
        .set("ProductName", "emergency-backup")
        .set("OriginalFilename", "main_emergency-backup.exe")
        .set("FileDescription", "Emergency-backup tool service")
        // manually set version 1.0.0.0
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, 0x0001000000000000);
        res.compile()?;
    }
    
    Ok(())
}