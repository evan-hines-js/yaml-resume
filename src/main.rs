mod html;
mod render;
mod schema;

use clap::Parser;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// Turn a YAML resume into a print-ready HTML page
#[derive(Parser)]
struct Args {
    /// The YAML resume
    input: PathBuf,

    /// Where to write the page
    #[arg(short, long, default_value = "resume.html")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let Args { input, output } = Args::parse();
    let yaml = fs::read_to_string(&input).map_err(|e| format!("{}: {e}", input.display()))?;
    let resume = serde_yaml::from_str(&yaml).map_err(|e| format!("{}: {e}", input.display()))?;
    fs::write(&output, render::render(&resume))
        .map_err(|e| format!("{}: {e}", output.display()))?;
    println!("Wrote {}", output.display());
    Ok(())
}
