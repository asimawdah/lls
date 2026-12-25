use clap::Parser;
use owo_colors::OwoColorize;
use std::{fs, io, path::{Path, PathBuf}, process::ExitCode};

#[derive(Parser)]
#[command(name="lls", version, about="A colorful, human-friendly directory listing tool")]
struct Args {
    /// Include hidden files
    #[arg(short='a', long)]
    all: bool,
    /// Use long listing format
    #[arg(short='l', long)]
    long: bool,
    /// Sort directories before files
    #[arg(short='d', long="dirs-first", default_value_t=true, action=clap::ArgAction::Set)]
    dirs_first: bool,
    /// Sort by file size (largest first)
    #[arg(short='S', long)]
    size: bool,
    /// Sort by modification time (newest first)
    #[arg(short='t', long)]
    time: bool,
    /// Show file sizes in human-readable units
    #[arg(short='h', long)]
    human_readable: bool,
    /// Do not use terminal colors
    #[arg(long)]
    no_color: bool,
    /// Directory to list
    #[arg(default_value=".")]
    path: PathBuf,
}

fn human_size(n: u64) -> String {
    let units = ["B","K","M","G","T"];
    let mut value=n as f64; let mut i=0;
    while value>=1024.0 && i<units.len()-1 { value/=1024.0; i+=1; }
    if i==0 { format!("{n}B") } else { format!("{value:.1}{}",units[i]) }
}
fn render_name(path:&Path, is_dir:bool, executable:bool, no_color:bool)->String {
    let name=path.file_name().unwrap_or_default().to_string_lossy();
    if no_color { return if is_dir { format!("{name}/") } else { name.into_owned() }; }
    if is_dir { format!("{}/",name.blue().bold()) }
    else if executable { name.green().bold().to_string() }
    else if path.extension().is_some_and(|e| ["zip","gz","tar","xz","7z"].contains(&e.to_string_lossy().to_lowercase().as_str())) { name.red().to_string() }
    else if path.extension().is_some_and(|e| ["png","jpg","jpeg","gif","svg","webp"].contains(&e.to_string_lossy().to_lowercase().as_str())) { name.magenta().to_string() }
    else { name.to_string() }
}
fn run(args:Args)->io::Result<()> {
    let mut entries=fs::read_dir(&args.path)?.filter_map(Result::ok).filter(|e| {
        args.all || !e.file_name().to_string_lossy().starts_with('.')
    }).collect::<Vec<_>>();
    entries.sort_by(|a,b| {
        let am=a.metadata().ok(); let bm=b.metadata().ok();
        if args.dirs_first {
            let ad=am.as_ref().is_some_and(|m|m.is_dir()); let bd=bm.as_ref().is_some_and(|m|m.is_dir());
            if ad!=bd { return bd.cmp(&ad); }
        }
        if args.size { return bm.map(|m|m.len()).unwrap_or(0).cmp(&am.map(|m|m.len()).unwrap_or(0)); }
        if args.time { return bm.and_then(|m|m.modified().ok()).cmp(&am.and_then(|m|m.modified().ok())); }
        a.file_name().to_string_lossy().to_lowercase().cmp(&b.file_name().to_string_lossy().to_lowercase())
    });
    for entry in entries {
        let path=entry.path(); let meta=entry.metadata()?; let dir=meta.is_dir();
        let executable= {
            #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; meta.permissions().mode() & 0o111 != 0 }
            #[cfg(not(unix))] { false }
        };
        let name=render_name(&path,dir,executable,args.no_color);
        if args.long {
            #[cfg(unix)] let mode = { use std::os::unix::fs::PermissionsExt; format!("{:o}",meta.permissions().mode() & 0o777) };
            #[cfg(not(unix))] let mode = if meta.permissions().readonly() {"r--"} else {"rw-"}.to_string();
            let size=if args.human_readable {human_size(meta.len())} else {meta.len().to_string()};
            println!("{:>4} {:>10} {:>8} {}",mode, size, if dir {"dir"} else {"file"},name);
        } else { println!("{name}"); }
    }
    Ok(())
}
fn main()->ExitCode {
    let args=Args::parse();
    match run(args) { Ok(())=>ExitCode::SUCCESS, Err(e)=>{eprintln!("lls: {e}");ExitCode::FAILURE} }
}
