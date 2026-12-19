use crate::binary::{load_binary, BinaryInfo};
use crate::disassembler::Disassembler;
use crate::output::OutputWriter;
use colored::*;
use std::path::Path;
use std::path::PathBuf;

pub struct Decompiler {
    binary_info: BinaryInfo,
    verbose: bool,
}

impl Decompiler {
    pub fn new(input_path: &Path, verbose: bool) -> Result<Self, String> {
        let binary_info = load_binary(input_path)?;
        Ok(Self {
            binary_info,
            verbose,
        })
    }

    pub fn analyze(
        &self,
        output_dir: &Option<PathBuf>,
        symbols_only: bool,
        format: &str,
    ) -> Result<(), String> {
        self.print_binary_info();

        if self.verbose {
            self.print_sections();
        }

        if !symbols_only {
            self.decompile_functions()?;
        }

        if let Some(output_dir) = output_dir {
            let writer = OutputWriter::new(output_dir, format)?;
            writer.write(&self.binary_info)?;
            println!("{}: Results written to {}", "Output".cyan(), output_dir.display());
        }

        Ok(())
    }

    fn print_binary_info(&self) {
        println!("{}", "Binary Information".bright_yellow().bold());
        println!("  {}: {}", "File".cyan(), self.binary_info.path);
        println!("  {}: {}", "Architecture".cyan(), self.binary_info.architecture);
        println!(
            "  {}: 0x{:x}",
            "Entry Point".cyan(),
            self.binary_info.entry_point
        );
        println!(
            "  {:?}",
            "Binary Type".cyan()
        );
    }

    fn print_sections(&self) {
        println!("\n{}", "Sections".bright_yellow().bold());
        for section in &self.binary_info.sections {
            println!(
                "  {} - 0x{:x} ({} bytes) [{}{}{}]",
                section.name.bright_white(),
                section.address,
                section.size,
                if section.is_executable { "X" } else { "-" },
                if section.is_readable { "R" } else { "-" },
                if section.is_writable { "W" } else { "-" }
            );
        }
    }

    fn decompile_functions(&self) -> Result<(), String> {
        println!("\n{}", "Function Analysis".bright_yellow().bold());

        // Find executable sections
        let text_sections: Vec<_> = self
            .binary_info
            .sections
            .iter()
            .filter(|s| s.is_executable)
            .collect();

        if text_sections.is_empty() {
            println!("  {}", "No executable sections found".dimmed());
            return Ok(());
        }

        for section in text_sections {
            println!("  {} section at 0x{:x}", section.name.bright_white(), section.address);

            // Attempt to disassemble
            let _disassembler = Disassembler::new(&self.binary_info.architecture);

            // Note: Actual disassembly would require reading the section bytes
            // This is a placeholder for the full implementation
            println!("    {}", "Function detection would go here".dimmed());
        }

        Ok(())
    }
}
