use goblin::elf::Elf;
use goblin::pe::PE;
use goblin::mach::Mach;
use object::{Object, ObjectSection};
use std::fs;
use std::path::Path;

#[derive(Debug)]
pub enum BinaryType {
    Elf(Elf<'static>),
    Pe(PE<'static>),
    Mach(Mach<'static>),
    Unknown,
}

#[derive(Debug)]
pub struct BinaryInfo {
    pub path: String,
    pub binary_type: BinaryType,
    pub architecture: String,
    pub entry_point: u64,
    pub sections: Vec<SectionInfo>,
}

#[derive(Debug, Clone)]
pub struct SectionInfo {
    pub name: String,
    pub address: u64,
    pub size: u64,
    pub is_executable: bool,
    pub is_readable: bool,
    pub is_writable: bool,
}

pub fn load_binary(path: &Path) -> Result<BinaryInfo, String> {
    let data = fs::read(path).map_err(|e| format!("Failed to read file: {}", e))?;

    // Try to detect binary type
    let binary_type = if let Ok(elf) = goblin::elf::Elf::parse(&data) {
        BinaryType::Elf(elf)
    } else if let Ok(pe) = goblin::pe::PE::parse(&data) {
        BinaryType::Pe(pe)
    } else if let Ok(mach) = goblin::mach::Mach::parse(&data) {
        BinaryType::Mach(mach)
    } else {
        BinaryType::Unknown
    };

    // Use object crate for more detailed analysis
    let file = object::File::parse(&*data).map_err(|e| format!("Failed to parse object file: {}", e))?;

    let architecture = file.architecture().name().to_string();
    let entry_point = file.entry();

    let mut sections = Vec::new();
    for section in file.sections() {
        if let Ok(name) = section.name() {
            let section_info = SectionInfo {
                name: name.to_string(),
                address: section.address(),
                size: section.size(),
                is_executable: section.flags().is_executable(),
                is_readable: section.flags().is_readable(),
                is_writable: section.flags().is_writable(),
            };
            sections.push(section_info);
        }
    }

    Ok(BinaryInfo {
        path: path.display().to_string(),
        binary_type,
        architecture,
        entry_point,
        sections,
    })
}
