use std::fs;
use std::path::PathBuf;

use crate::cpu::PC_START;

pub const MEM_SIZE: usize = usize::pow(2, 16);

pub struct Memory {
    internal: [u16; MEM_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        Memory {
            internal: [0; MEM_SIZE],
        }
    }

    pub fn set_program(&mut self, program: PathBuf) -> Result<(), String> {
        let program_bytes = fs::read(&program)
            .map_err(|e| format!("Error reading program {:?}: {}", program, e))?;

        if program_bytes.len() % 2 != 0 {
            return Err("Program size must be an even number of bytes".to_string());
        }

        let start = PC_START as usize;
        let word_count = program_bytes.len() / 2;

        if start + word_count > MEM_SIZE {
            return Err("Program does not fit in memory".to_string());
        }

        for (i, pair) in program_bytes.chunks_exact(2).enumerate() {
            self.internal[start + i] = u16::from_be_bytes([pair[0], pair[1]]);
        }

        Ok(())
    }

    pub fn get_word(&self, i: usize) -> Option<&u16> {
        self.internal.get(i)
    }

    pub fn set_word(&mut self, i: usize, w: u16) -> Result<(), String> {
        if MEM_SIZE <= i {
            return Err(format!(
                "Out of bounds. Word can't be set beyond index {}, but tried to set word at index {}",
                MEM_SIZE - 1,
                i
            ));
        }
        self.internal[i] = w;
        Ok(())
    }
}
