use crate::binary::BinaryInfo;
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
struct OutputData {
    file: String,
    architecture: String,
    entry_point: String,
    sections: Vec<SectionOutput>,
}

#[derive(Serialize)]
struct SectionOutput {
    name: String,
    address: String,
    size: u64,
    permissions: String,
}

pub struct OutputWriter {
    output_dir: String,
    format: String,
}

impl OutputWriter {
    pub fn new(output_dir: &Path, format: &str) -> Result<Self, String> {
        if !output_dir.exists() {
            fs::create_dir_all(output_dir)
                .map_err(|e| format!("Failed to create output directory: {}", e))?;
        }

        Ok(Self {
            output_dir: output_dir.display().to_string(),
            format: format.to_string(),
        })
    }

    pub fn write(&self, binary_info: &BinaryInfo) -> Result<(), String> {
        let output_data = OutputData {
            file: binary_info.path.clone(),
            architecture: binary_info.architecture.clone(),
            entry_point: format!("0x{:x}", binary_info.entry_point),
            sections: binary_info
                .sections
                .iter()
                .map(|s| SectionOutput {
                    name: s.name.clone(),
                    address: format!("0x{:x}", s.address),
                    size: s.size,
                    permissions: format!(
                        "{}{}{}",
                        if s.is_executable { "X" } else { "-" },
                        if s.is_readable { "R" } else { "-" },
                        if s.is_writable { "W" } else { "-" }
                    ),
                })
                .collect(),
        };

        let output_path = Path::new(&self.output_dir).join("decompile_output");

        match self.format.as_str() {
            "json" => {
                let json_path = output_path.with_extension("json");
                let json = serde_json::to_string_pretty(&output_data)
                    .map_err(|e| format!("Failed to serialize JSON: {}", e))?;
                fs::write(&json_path, json)
                    .map_err(|e| format!("Failed to write JSON output: {}", e))?;
            }
            "text" | _ => {
                let txt_path = output_path.with_extension("txt");
                let text = self.format_text(&output_data);
                fs::write(&txt_path, text)
                    .map_err(|e| format!("Failed to write text output: {}", e))?;
            }
        }

        Ok(())
    }

    fn format_text(&self, data: &OutputData) -> String {
        let mut output = String::new();
        output.push_str("=== NATIONAL RUST DECOMPILER OUTPUT ===\n\n");
        output.push_str(&format!("File: {}\n", data.file));
        output.push_str(&format!("Architecture: {}\n", data.architecture));
        output.push_str(&format!("Entry Point: {}\n\n", data.entry_point));
        output.push_str("Sections:\n");
        output.push_str(&format!("{:<20} {:<18} {:<12} {}\n", "Name", "Address", "Size", "Permissions"));
        output.push_str(&format!("{}", "-".repeat(70)));
        output.push('\n');

        for section in &data.sections {
            output.push_str(&format!(
                "{:<20} {:<18} {:<12} {}\n",
                section.name, section.address, section.size, section.permissions
            ));
        }

        output
    }
}
