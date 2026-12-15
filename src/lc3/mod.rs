use std::io::{self, Write};
use std::path::PathBuf;

use crate::memory::MEM_SIZE;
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
        let mut input = InputState::new();

        loop {
            let pc = self.cpu.registers.pc;
            let instruction = self.read_memory(pc)?;
            self.cpu.registers.pc = pc.checked_add(1).ok_or_else(|| {
                format!(
                    "Program counter out of bounds: cannot increment {:#06x}",
                    pc
                )
            })?;

            let opcode = instruction >> 12;
            match opcode {
                0x0 => self.br(instruction)?,
                0x1 => self.add(instruction),
                0x2 => self.ld(instruction)?,
                0x3 => self.st(instruction)?,
                0x4 => self.jsr(instruction)?,
                0x5 => self.and(instruction),
                0x6 => self.ldr(instruction)?,
                0x7 => self.str(instruction)?,
                0x8 => self.rti()?,
                0x9 => self.not(instruction),
                0xA => self.ldi(instruction)?,
                0xB => self.sti(instruction)?,
                0xC => self.jmp(instruction),
                0xE => self.lea(instruction)?,
                0xF => match instruction & 0xFF {
                    0x20 => self.getc()?,
                    0x21 => self.out()?,
                    0x22 => self.puts()?,
                    0x23 => self.in_char()?,
                    0x24 => self.putsp()?,
                    0x25 => return Ok(()),
                    0x26 => self.getc_nb(&mut input)?,
                    vector => {
                        return Err(format!(
                            "Unsupported trap vector {:#x} at PC {:#06x}",
                            vector, pc
                        ));
                    }
                },
                _ => {
                    return Err(format!(
                        "Unsupported opcode {:#x} at PC {:#06x}",
                        opcode, pc
                    ));
                }
            }
        }
    }

    fn read_memory(&self, address: u16) -> Result<u16, String> {
        if address as usize >= MEM_SIZE {
            return Err(format!(
                "Memory read out of bounds at address {:#06x}",
                address
            ));
        }

        self.memory
            .get_word(address as usize)
            .copied()
            .ok_or_else(|| format!("Memory read out of bounds at address {:#06x}", address))
    }

    fn write_memory(&mut self, address: u16, value: u16) -> Result<(), String> {
        if address as usize >= MEM_SIZE {
            return Err(format!(
                "Memory write out of bounds at address {:#06x}",
                address
            ));
        }

        self.memory.set_word(address as usize, value)
    }

    fn br(&mut self, instruction: u16) -> Result<(), String> {
        let cond_flag = (instruction >> 9) & 0x7;
        if cond_flag & self.cpu.registers.cond != 0 {
            let offset = sign_extend(instruction & 0x1FF, 9);
            let target = add_offset(self.cpu.registers.pc, offset)?;
            self.cpu.registers.pc = target;
        }
        Ok(())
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

    fn not(&mut self, instruction: u16) {
        let dr = (instruction >> 9) & 0x7;
        let sr = (instruction >> 6) & 0x7;
        let value = !self.cpu.registers.get(sr);
        self.cpu.registers.update(dr, value);
        self.cpu.registers.update_r_condition_reg(dr);
    }

    fn ld(&mut self, instruction: u16) -> Result<(), String> {
        let dr = (instruction >> 9) & 0x7;
        let offset = sign_extend(instruction & 0x1FF, 9);
        let address = add_offset(self.cpu.registers.pc, offset)?;
        let value = self.read_memory(address)?;
        self.cpu.registers.update(dr, value);
        self.cpu.registers.update_r_condition_reg(dr);
        Ok(())
    }

    fn st(&mut self, instruction: u16) -> Result<(), String> {
        let sr = (instruction >> 9) & 0x7;
        let offset = sign_extend(instruction & 0x1FF, 9);
        let address = add_offset(self.cpu.registers.pc, offset)?;
        let value = self.cpu.registers.get(sr);
        self.write_memory(address, value)
    }

    fn ldr(&mut self, instruction: u16) -> Result<(), String> {
        let dr = (instruction >> 9) & 0x7;
        let base = (instruction >> 6) & 0x7;
        let offset = sign_extend(instruction & 0x3F, 6);
        let address = add_offset(self.cpu.registers.get(base), offset)?;
        let value = self.read_memory(address)?;
        self.cpu.registers.update(dr, value);
        self.cpu.registers.update_r_condition_reg(dr);
        Ok(())
    }

    fn str(&mut self, instruction: u16) -> Result<(), String> {
        let sr = (instruction >> 9) & 0x7;
        let base = (instruction >> 6) & 0x7;
        let offset = sign_extend(instruction & 0x3F, 6);
        let address = add_offset(self.cpu.registers.get(base), offset)?;
        let value = self.cpu.registers.get(sr);
        self.write_memory(address, value)
    }

    fn ldi(&mut self, instruction: u16) -> Result<(), String> {
        let dr = (instruction >> 9) & 0x7;
        let offset = sign_extend(instruction & 0x1FF, 9);
        let pointer_address = add_offset(self.cpu.registers.pc, offset)?;
        let target_address = self.read_memory(pointer_address)?;
        let value = self.read_memory(target_address)?;
        self.cpu.registers.update(dr, value);
        self.cpu.registers.update_r_condition_reg(dr);
        Ok(())
    }

    fn sti(&mut self, instruction: u16) -> Result<(), String> {
        let sr = (instruction >> 9) & 0x7;
        let offset = sign_extend(instruction & 0x1FF, 9);
        let pointer_address = add_offset(self.cpu.registers.pc, offset)?;
        let target_address = self.read_memory(pointer_address)?;
        let value = self.cpu.registers.get(sr);
        self.write_memory(target_address, value)
    }

    fn lea(&mut self, instruction: u16) -> Result<(), String> {
        let dr = (instruction >> 9) & 0x7;
        let offset = sign_extend(instruction & 0x1FF, 9);
        let address = add_offset(self.cpu.registers.pc, offset)?;
        self.cpu.registers.update(dr, address);
        self.cpu.registers.update_r_condition_reg(dr);
        Ok(())
    }

    fn jmp(&mut self, instruction: u16) {
        let base = (instruction >> 6) & 0x7;
        self.cpu.registers.pc = self.cpu.registers.get(base);
    }

    fn jsr(&mut self, instruction: u16) -> Result<(), String> {
        let long_flag = (instruction >> 11) & 0x1;
        if long_flag == 1 {
            let offset = sign_extend(instruction & 0x7FF, 11);
            let target = add_offset(self.cpu.registers.pc, offset)?;
            self.cpu.registers.update(7, self.cpu.registers.pc);
            self.cpu.registers.pc = target;
        } else {
            self.cpu.registers.update(7, self.cpu.registers.pc);
            let base = (instruction >> 6) & 0x7;
            self.cpu.registers.pc = self.cpu.registers.get(base);
        }
        Ok(())
    }

    fn rti(&mut self) -> Result<(), String> {
        let sp = self.cpu.registers.get(6);
        let pc = self.read_memory(sp)?;
        let psr_address = sp.checked_add(1).ok_or_else(|| {
            format!(
                "RTI stack pointer out of bounds: cannot read from {:#06x}",
                sp
            )
        })?;
        let psr = self.read_memory(psr_address)?;
        let new_sp = sp.checked_add(2).ok_or_else(|| {
            format!(
                "RTI stack pointer out of bounds: cannot increment {:#06x}",
                sp
            )
        })?;
        self.cpu.registers.update(6, new_sp);
        self.cpu.registers.update(8, pc);
        self.cpu.registers.update(9, psr & 0x7);
        Ok(())
    }

    fn getc(&mut self) -> Result<(), String> {
        let byte = read_input_byte()?;
        self.cpu.registers.update(0, byte as u16);
        self.cpu.registers.update_r_condition_reg(0);
        Ok(())
    }

    fn getc_nb(&mut self, input: &mut InputState) -> Result<(), String> {
        input.enable_raw_mode()?;
        let byte = read_input_byte_nonblocking()?.unwrap_or(0);
        self.cpu.registers.update(0, byte as u16);
        self.cpu.registers.update_r_condition_reg(0);
        Ok(())
    }

    fn out(&self) -> Result<(), String> {
        let byte = self.cpu.registers.get(0) as u8;
        let mut stdout = io::stdout().lock();
        stdout
            .write_all(&[byte])
            .map_err(|x| format!("OUT failed: {}", x))?;
        stdout
            .flush()
            .map_err(|x| format!("OUT flush failed: {}", x))?;
        Ok(())
    }

    fn puts(&self) -> Result<(), String> {
        let mut address = self.cpu.registers.get(0);
        let mut stdout = io::stdout().lock();

        loop {
            let word = self.read_memory(address)?;
            if word == 0 {
                stdout
                    .flush()
                    .map_err(|x| format!("PUTS flush failed: {}", x))?;
                return Ok(());
            }

            stdout
                .write_all(&[(word & 0xFF) as u8])
                .map_err(|x| format!("PUTS failed: {}", x))?;
            address = address
                .checked_add(1)
                .ok_or_else(|| "PUTS failed: unterminated string at end of memory".to_string())?;
        }
    }

    fn in_char(&mut self) -> Result<(), String> {
        {
            let mut stdout = io::stdout().lock();
            stdout
                .write_all(b"Input a character> ")
                .map_err(|x| format!("IN failed: {}", x))?;
            stdout
                .flush()
                .map_err(|x| format!("IN flush failed: {}", x))?;
        }

        let byte = read_input_byte()?;

        {
            let mut stdout = io::stdout().lock();
            stdout
                .write_all(&[byte])
                .map_err(|x| format!("IN echo failed: {}", x))?;
            stdout
                .flush()
                .map_err(|x| format!("IN echo flush failed: {}", x))?;
        }

        self.cpu.registers.update(0, byte as u16);
        self.cpu.registers.update_r_condition_reg(0);
        Ok(())
    }

    fn putsp(&self) -> Result<(), String> {
        let mut address = self.cpu.registers.get(0);
        let mut stdout = io::stdout().lock();

        loop {
            let word = self.read_memory(address)?;
            if word == 0 {
                stdout
                    .flush()
                    .map_err(|x| format!("PUTSP flush failed: {}", x))?;
                return Ok(());
            }

            let low = (word & 0xFF) as u8;
            let high = (word >> 8) as u8;
            stdout
                .write_all(&[low])
                .map_err(|x| format!("PUTSP failed: {}", x))?;
            if high != 0 {
                stdout
                    .write_all(&[high])
                    .map_err(|x| format!("PUTSP failed: {}", x))?;
            }
            address = address
                .checked_add(1)
                .ok_or_else(|| "PUTSP failed: unterminated string at end of memory".to_string())?;
        }
    }
}

// LC-3 extension: non-blocking getc uses InputState for a new type of TRAP.
// This allows me to demonstrate the LC-3 functionality using the snake game compiled into program/
// While this complicates the machine, it's a better demonstration of Rust code working at system-design level.
struct InputState {
    terminal: Option<TerminalGuard>,
    terminal_checked: bool,
}

impl InputState {
    fn new() -> Self {
        InputState {
            terminal: None,
            terminal_checked: false,
        }
    }

    fn enable_raw_mode(&mut self) -> Result<(), String> {
        if !self.terminal_checked {
            self.terminal = TerminalGuard::enable_for_stdin()?;
            self.terminal_checked = true;
        }
        Ok(())
    }
}

struct TerminalGuard {
    original: libc::termios,
}

impl TerminalGuard {
    fn enable_for_stdin() -> Result<Option<Self>, String> {
        let fd = libc::STDIN_FILENO;

        if unsafe { libc::isatty(fd) } != 1 {
            return Ok(None);
        }

        let mut original: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut original) } != 0 {
            return Err(format!(
                "GETC_NB terminal setup failed: {}",
                io::Error::last_os_error()
            ));
        }

        let mut raw = original;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
        raw.c_iflag &= !(libc::IXON | libc::ICRNL);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;

        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) } != 0 {
            return Err(format!(
                "GETC_NB terminal setup failed: {}",
                io::Error::last_os_error()
            ));
        }

        Ok(Some(TerminalGuard { original }))
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.original);
        }
    }
}

fn read_input_byte() -> Result<u8, String> {
    loop {
        let mut byte = 0u8;
        let read = unsafe {
            libc::read(
                libc::STDIN_FILENO,
                &mut byte as *mut u8 as *mut libc::c_void,
                1,
            )
        };

        if read == 1 {
            return Ok(byte);
        }
        if read == 0 {
            return Err("Input failed: end of input".to_string());
        }

        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        return Err(format!("Input failed: {}", error));
    }
}

fn read_input_byte_nonblocking() -> Result<Option<u8>, String> {
    loop {
        let mut descriptor = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: libc::POLLIN,
            revents: 0,
        };

        let ready = unsafe { libc::poll(&mut descriptor, 1, 0) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(format!("GETC_NB poll failed: {}", error));
        }
        if ready == 0 {
            return Ok(None);
        }

        let mut byte = 0u8;
        let read = unsafe {
            libc::read(
                libc::STDIN_FILENO,
                &mut byte as *mut u8 as *mut libc::c_void,
                1,
            )
        };

        if read == 1 {
            return Ok(Some(byte));
        }
        if read == 0 {
            return Err("Input failed: end of input".to_string());
        }

        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::Interrupted {
            continue;
        }
        if error.kind() == io::ErrorKind::WouldBlock {
            return Ok(None);
        }
        return Err(format!("Input failed: {}", error));
    }
}

fn add_offset(base: u16, offset: u16) -> Result<u16, String> {
    let signed_offset = offset as i16 as i32;
    let target = base as i32 + signed_offset;
    if !(0..=u16::MAX as i32).contains(&target) {
        return Err(format!(
            "Address out of bounds: {:#06x} + {} = {}",
            base, signed_offset, target
        ));
    }
    Ok(target as u16)
}

fn sign_extend(value: u16, bits: u16) -> u16 {
    let shift = 16 - bits;
    (((value << shift) as i16) >> shift) as u16
}
