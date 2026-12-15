use vm::cpu::Cpu;
use vm::lc3::Lc3;
use vm::memory::Memory;

fn vm_with(words: &[(u16, u16)]) -> Lc3 {
    let mut memory = Memory::new();
    for &(address, word) in words {
        memory.set_word(address as usize, word).unwrap();
    }
    Lc3 {
        cpu: Cpu::new(),
        memory,
    }
}

#[test]
fn test_br_taken() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x5020),
        (0x3001, 0x0402),
        (0x3002, 0x1261),
        (0x3003, 0xF025),
        (0x3004, 0xF025),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r1, 0);
    assert_eq!(lc3.cpu.registers.pc, 0x3005);
}

#[test]
fn test_ld_st() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x2203),
        (0x3001, 0x1461),
        (0x3002, 0x3403),
        (0x3003, 0xF025),
        (0x3004, 0x0042),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r1, 0x0042);
    assert_eq!(lc3.cpu.registers.r2, 0x0043);
    assert_eq!(lc3.memory.get_word(0x3006).copied(), Some(0x0043));
}

#[test]
fn test_ldr_str() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x2404),
        (0x3001, 0x66BF),
        (0x3002, 0x7681),
        (0x3003, 0xF025),
        (0x3005, 0x3010),
        (0x300F, 0x1234),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r3, 0x1234);
    assert_eq!(lc3.memory.get_word(0x3011).copied(), Some(0x1234));
}

#[test]
fn test_ldi_sti() {
    let mut lc3 = vm_with(&[
        (0x3000, 0xA204),
        (0x3001, 0xB204),
        (0x3002, 0xF025),
        (0x3005, 0x3010),
        (0x3006, 0x3011),
        (0x3010, 0xBEEF),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r1, 0xBEEF);
    assert_eq!(lc3.memory.get_word(0x3011).copied(), Some(0xBEEF));
}

#[test]
fn test_lea_not() {
    let mut lc3 = vm_with(&[
        (0x3000, 0xE805),
        (0x3001, 0x5020),
        (0x3002, 0x9200),
        (0x3003, 0xF025),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r4, 0x3006);
    assert_eq!(lc3.cpu.registers.r1, 0xFFFF);
    assert_eq!(lc3.cpu.registers.cond, 4);
}

#[test]
fn test_jmp() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x2203),
        (0x3001, 0xC040),
        (0x3002, 0xF025),
        (0x3004, 0x3006),
        (0x3006, 0xF025),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.pc, 0x3007);
}

#[test]
fn test_jsr_ret() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x4804),
        (0x3001, 0xF025),
        (0x3005, 0xC1C0),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r7, 0x3001);
    assert_eq!(lc3.cpu.registers.pc, 0x3002);
}

#[test]
fn test_jsrr_ret() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x2404),
        (0x3001, 0x4080),
        (0x3002, 0xF025),
        (0x3005, 0x3006),
        (0x3006, 0xC1C0),
    ]);
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.r7, 0x3002);
    assert_eq!(lc3.cpu.registers.pc, 0x3003);
}

#[test]
fn test_rti() {
    let mut lc3 = vm_with(&[
        (0x3000, 0x8000),
        (0x3005, 0xF025),
        (0x4000, 0x3005),
        (0x4001, 0x0004),
    ]);
    lc3.cpu.registers.r6 = 0x4000;
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.cpu.registers.pc, 0x3006);
    assert_eq!(lc3.cpu.registers.r6, 0x4002);
    assert_eq!(lc3.cpu.registers.cond, 4);
}

#[test]
fn test_reserved_and_bad_trap() {
    let mut reserved = vm_with(&[(0x3000, 0xD000)]);
    assert!(reserved.run().is_err());

    let mut trap = vm_with(&[(0x3000, 0xF026)]);
    assert!(trap.run().is_err());
}

#[test]
fn test_main_program() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new(env!("CARGO_BIN_EXE_vm"))
        .args(["--program", "program/main.lc3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.as_mut().unwrap().write_all(b"AB").unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert_eq!(output.stdout, b"GETC> A\nInput a character> B Done!\n");
}
