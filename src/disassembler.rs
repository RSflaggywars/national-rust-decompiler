use capstone::{Capstone, CsArch, CsMode};

pub struct Disassembler {
    cs: Capstone,
}

impl Disassembler {
    pub fn new(arch: &str) -> Result<Self, String> {
        let (cs_arch, cs_mode) = match arch.to_lowercase().as_str() {
            "x86_64" | "x64" => (CsArch::ARCH_X86, CsMode::MODE_64),
            "x86" | "i386" => (CsArch::ARCH_X86, CsMode::MODE_32),
            "arm64" | "aarch64" => (CsArch::ARCH_ARM64, CsMode::MODE_ARM),
            "arm" => (CsArch::ARCH_ARM, CsMode::MODE_ARM),
            _ => return Err(format!("Unsupported architecture: {}", arch)),
        };

        let cs = Capstone::new(cs_arch, cs_mode)
            .map_err(|e| format!("Failed to initialize Capstone: {}", e))?
            .detail(true)
            .mode(cs_mode)
            .build()
            .map_err(|e| format!("Failed to build Capstone: {}", e))?;

        Ok(Self { cs })
    }

    pub fn disassemble(&self, code: &[u8], address: u64) -> Result<Vec<Instruction>, String> {
        let insns = self
            .cs
            .disasm_all(code, address)
            .map_err(|e| format!("Disassembly failed: {}", e))?;

        let mut instructions = Vec::new();
        for insn in insns.iter() {
            instructions.push(Instruction {
                address: insn.address(),
                bytes: insn.bytes().to_vec(),
                mnemonic: insn.mnemonic().unwrap_or("???").to_string(),
                operands: insn.op_str().unwrap_or("").to_string(),
            });
        }

        Ok(instructions)
    }
}

#[derive(Debug, Clone)]
pub struct Instruction {
    pub address: u64,
    pub bytes: Vec<u8>,
    pub mnemonic: String,
    pub operands: String,
}

impl Instruction {
    pub fn to_string(&self) -> String {
        let bytes_str: Vec<String> = self.bytes.iter().map(|b| format!("{:02x}", b)).collect();
        format!(
            "0x{:x}: {:20} {} {}",
            self.address,
            bytes_str.join(" "),
            self.mnemonic,
            self.operands
        )
    }
}
