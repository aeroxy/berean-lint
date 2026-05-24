use anyhow::Result;
use clap::Parser;
use colored::*;
use std::fs;
use std::path::PathBuf;

mod rules;

#[derive(Parser, Debug)]
#[command(author, version, about = "Berean-Lint: Sanctify your syntax", long_about = None)]
struct Args {
    #[arg(default_value = ".")]
    path: PathBuf,

    #[arg(long)]
    repent: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    println!("Scanning AST...");
    Ok(())
}
