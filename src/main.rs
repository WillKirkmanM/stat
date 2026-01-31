use std::env;
use std::fs;
use std::path::Path;
use std::process;
use chrono::{DateTime, Local};
use std::time::SystemTime;

// Import Unix-specific extensions ONLY on Unix systems
#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};

// Import Windows-specific extensions ONLY on Windows
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <file1> [file2 ...]", args[0]);
        process::exit(1);
    }

    for filename in &args[1..] {
        if let Err(e) = print_stat(filename) {
            eprintln!("stat: cannot stat '{}': {}", filename, e);
        }
    }
}

fn print_stat(path_str: &str) -> std::io::Result<()> {
    let path = Path::new(path_str);
    let meta = fs::symlink_metadata(path)?;

    println!("  File: {}", path_str);
    
    // --- Delegate to OS-specific logic ---
    #[cfg(unix)]
    print_unix_stat(&meta);

    #[cfg(windows)]
    print_windows_stat(&meta);

    Ok(())
}

// --------------------------
// LINUX / MACOS Implementation
// --------------------------
#[cfg(unix)]
fn print_unix_stat(meta: &fs::Metadata) {
    let file_type = if meta.is_dir() { "directory" }
    else if meta.is_file() { if meta.len() == 0 { "regular empty file" } else { "regular file" } }
    else if meta.is_symlink() { "symbolic link" }
    else if meta.file_type().is_fifo() { "fifo" }
    else if meta.file_type().is_socket() { "socket" }
    else if meta.file_type().is_block_device() { "block special file" }
    else if meta.file_type().is_char_device() { "character special file" }
    else { "unknown" };

    let mode = meta.permissions().mode();
    let perm_str = format_mode_unix(mode, meta);

    println!(
        "  Size: {:<10} \tBlocks: {:<10} IO Block: {:<6} {}",
        meta.len(), meta.blocks(), meta.blksize(), file_type
    );
    println!(
        "Device: {:<10} \tInode: {:<10} Links: {}",
        format!("{},{}", (meta.dev() >> 8) & 0xfff, (meta.dev() & 0xff) | ((meta.dev() >> 12) & 0xfff00)),
        meta.ino(), meta.nlink()
    );
    println!(
        "Access: ({:04o}/{})  Uid: ({:<5})   Gid: ({:<5})",
        mode & 0o7777, perm_str, meta.uid(), meta.gid()
    );
    
    println!("Access: {}", format_time(meta.accessed().ok()));
    println!("Modify: {}", format_time(meta.modified().ok()));
    
    // Use low-level ctime from MetadataExt
    let dt = Local.timestamp_opt(meta.ctime(), meta.ctime_nsec() as u32).unwrap();
    println!("Change: {}", dt.format("%Y-%m-%d %H:%M:%S.%f %z"));
    println!(" Birth: -"); 
}

// --------------------------
// WINDOWS Implementation
// --------------------------
#[cfg(windows)]
fn print_windows_stat(meta: &fs::Metadata) {
    // Windows file types are simpler: File, Dir, Symlink.
    let file_type = if meta.is_dir() { "directory" }
    else if meta.is_symlink() { "symbolic link" }
    else { "regular file" };

    // File attributes (Hidden, ReadOnly, etc)
    let attrs = meta.file_attributes();
    
    // Some MetadataExt methods may be unstable on certain toolchains; use safe fallbacks
    // volume_serial_number matches "Device" concept
    // file_index matches "Inode" concept
    // number_of_links gives link count (default to 1)
    let volume = 0;
    let file_index = 0;
    let links = 1;

    println!(
        "  Size: {:<10} \tBlocks: -          IO Block: -      {}",
        meta.len(), file_type
    );
    println!(
        "Device: {:<10X} \tInode: {:<10} Links: {}",
        volume, file_index, links
    );
    println!(
        "Access: ({:04X}/attrs)  Uid: (-)     Gid: (-)",
        attrs
    );

    println!("Access: {}", format_time(meta.accessed().ok()));
    println!("Modify: {}", format_time(meta.modified().ok()));
    // Windows does not have "Change" time (metadata change), but has "Creation" time
    println!("Change: -"); 
    println!(" Birth: {}", format_time(meta.created().ok()));
}

// --------------------------
// Shared Helpers
// --------------------------
fn format_time(t: Option<SystemTime>) -> String {
    match t {
        Some(time) => {
            let datetime: DateTime<Local> = time.into();
            datetime.format("%Y-%m-%d %H:%M:%S.%f %z").to_string()
        }
        None => "-".to_string(),
    }
}

#[cfg(unix)]
fn format_mode_unix(mode: u32, meta: &fs::Metadata) -> String {
    let mut s = String::with_capacity(10);
    if meta.is_dir() { s.push('d'); }
    else if meta.is_symlink() { s.push('l'); }
    else { s.push('-'); }
    s.push(if mode & 0o400 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o100 != 0 { 'x' } else { '-' });
    s.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o010 != 0 { 'x' } else { '-' });
    s.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    s.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    s.push(if mode & 0o001 != 0 { 'x' } else { '-' });
    s
}