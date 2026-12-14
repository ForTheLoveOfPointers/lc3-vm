use std::path::PathBuf;

use crate::{cpu::Cpu, memory::Memory};

pub struct Lc3 {
    pub cpu: Cpu,
    pub memory: Memory,
}

impl Lc3 {
    pub fn new(program: PathBuf) -> Self {
        let mut lc3 = Lc3 {
            cpu: Cpu::new(),
            memory: Memory::new(),
        };
        lc3.memory
            .set_program(program)
            .map_err(|x| panic!("Program failed to be set in memory: {}", x));

        lc3
    }

    pub fn run(&mut self) -> Result<(), String> {
        loop {
            let pc = self.cpu.registers.pc;
            let instruction = self.memory.get_word(pc as usize);
            self.cpu.registers.pc = pc.wrapping_add(1);

            let opcode = instruction >> 12;
            println!(
                "operation {:#x} - value {:#x}",
                opcode,
                (instruction << 4) >> 4
            );
            match opcode {
                0x1 => self.add(instruction),
                0x5 => self.and(instruction),
                0xF if instruction & 0xFF == 0x25 => return Ok(()), // TRAP x25: HALT
                _ => {
                    return Err(format!(
                        "Unsupported opcode {:#x} at PC {:#06x}",
                        opcode, pc
                    ));
                }
            }
        }
    }

    fn add(&mut self, instruction: u16) {
        let dr = (instruction >> 9) & 0x7;
        let sr1 = (instruction >> 6) & 0x7;
        let sr2 = instruction & 0x7;
        let imm_flag = (instruction >> 5) & 0x1;

        let val1 = self.cpu.registers.get(sr1);
        let val2 = if imm_flag == 1 {
            sign_extend(instruction & 0x1F, 5)
        } else {
            self.cpu.registers.get(sr2)
        };

        self.cpu.registers.update(dr, val1.wrapping_add(val2));
        self.cpu.registers.update_r_condition_reg(dr);
    }

    fn and(&mut self, instruction: u16) {
        let dr = (instruction >> 9) & 0x7;
        let sr1 = (instruction >> 6) & 0x7;
        let sr2 = instruction & 0x7;
        let imm_flag = (instruction >> 5) & 0x1;

        let val1 = self.cpu.registers.get(sr1);
        let val2 = if imm_flag == 1 {
            sign_extend(instruction & 0x1F, 5)
        } else {
            self.cpu.registers.get(sr2)
        };

        self.cpu.registers.update(dr, val1 & val2);
        self.cpu.registers.update_r_condition_reg(dr);
    }
}

fn sign_extend(value: u16, bits: u16) -> u16 {
    let shift = 16 - bits;
    (((value << shift) as i16) >> shift) as u16
}
