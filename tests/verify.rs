use vm::cpu::Cpu;
use vm::lc3::Lc3;
use vm::memory::Memory;

fn vm_with(words: &[(u16, u16)]) -> Lc3 {
    let mut memory = Memory::new();
    for &(address, word) in words {
        memory.set_word(address as usize, word);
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
    assert_eq!(lc3.memory.get_word(0x3006), 0x0043);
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
    assert_eq!(lc3.memory.get_word(0x3011), 0x1234);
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
    assert_eq!(lc3.memory.get_word(0x3011), 0xBEEF);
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

    let mut trap = vm_with(&[(0x3000, 0xF020)]);
    assert!(trap.run().is_err());
}

#[test]
fn test_main_program() {
    let mut lc3 = Lc3::new("program/main.lc3".into());
    assert!(lc3.run().is_ok());
    assert_eq!(lc3.memory.get_word(0x3030), 21);
    assert_eq!(lc3.memory.get_word(0x3032), 2);
    assert_eq!(lc3.memory.get_word(0x3033), 21);
    assert_eq!(lc3.memory.get_word(0x3031), (-21i16) as u16);
    assert_eq!(lc3.cpu.registers.r2, (-21i16) as u16);
    assert_eq!(lc3.cpu.registers.r4, 2);
    assert_eq!(lc3.cpu.registers.r6, 0x4000);
    assert_eq!(lc3.cpu.registers.cond, 2);
    assert_eq!(lc3.cpu.registers.pc, 0x3018);
}
