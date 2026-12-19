use clap::Parser;
use colored::*;
use std::path::PathBuf;

mod binary;
mod decompiler;
mod disassembler;
mod output;

use decompiler::Decompiler;

#[derive(Parser, Debug)]
#[command(
    name = "national-rust-decompiler",
    author = "Your Name",
    version = "0.1.0",
    about = "A Rust decompiler for analyzing compiled Rust binaries",
    long_about = "Decompiles Rust binaries to extract functions, structs, and attempt to reconstruct high-level information from compiled code."
)]
struct Args {
    /// Input binary file to decompile
    #[arg(required = true)]
    input: PathBuf,

    /// Output directory for decompiled results
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Only analyze symbols without disassembly
    #[arg(long)]
    symbols_only: bool,

    /// Output format (json, text)
    #[arg(short, long, default_value = "text")]
    format: String,
}

fn main() {
    let args = Args::parse();

    println!("{}", "National Rust Decompiler".bright_cyan().bold());
    println!("{}\n", "━".repeat(50).dimmed());

    if !args.input.exists() {
        eprintln!("{}: Input file '{}' does not exist", "Error".red(), args.input.display());
        std::process::exit(1);
    }

    let decompiler = match Decompiler::new(&args.input, args.verbose) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}: Failed to initialize decompiler: {}", "Error".red(), e);
            std::process::exit(1);
        }
    };

    println!("{}: {}\n", "Analyzing".yellow(), args.input.display());

    match decompiler.analyze(&args.output, args.symbols_only, &args.format) {
        Ok(_) => {
            println!("\n{}", "Decompilation complete!".green().bold());
            if let Some(output) = args.output {
                println!("{}: {}", "Output".cyan(), output.display());
            }
        }
        Err(e) => {
            eprintln!("{}: Decompilation failed: {}", "Error".red(), e);
            std::process::exit(1);
        }
    }
}
