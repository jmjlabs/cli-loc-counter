use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use cli_loc_counter::{FileStats, format_report, scan_path};

#[derive(Parser, Debug)]
#[command(
    name = "cli-loc-counter",
    version,
    about = "Fast multi-language lines-of-code analyzer"
)]
struct Cli {
    /// Directories or files to analyze (defaults to current directory)
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut report: BTreeMap<String, FileStats> = BTreeMap::new();

    for path in &cli.paths {
        if let Err(err) = scan_path(path, &mut report) {
            eprintln!("cli-loc-counter: {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    }

    print!("{}", format_report(&report));
    ExitCode::SUCCESS
}
