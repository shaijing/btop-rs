use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "btop", version, about = "A monitor of resources", long_about = None)]
pub struct Cli {
    #[arg(short = 'C', long = "config", value_name = "FILE")]
    pub config: Option<PathBuf>,
    #[arg(short = 't', long = "tty")]
    pub tty: bool,
    #[arg(short = 'l', long = "low-color")]
    pub low_color: bool,
}

pub fn parse_args() -> Cli { Cli::parse() }