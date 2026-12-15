# LC-3 VM

A small LC-3 virtual machine written in Rust. It loads a compiled LC-3 binary
into a 65,536-word memory array and executes instructions with a
fetch-decode-execute loop.

## Building and running

```bash
cargo run -- --program program/main.lc3
```

The included `program/main.lc3` is a compiled signed-array accumulator. It sums
`[12, -5, 0, 7, -3, 10]` with a looped subroutine, counts negative entries,
computes the two's complement of the sum through an indirectly called
subroutine, and restores a saved context with `RTI` before halting. It exercises
all non-I/O LC-3 opcodes and writes its results to memory:

- `x3030`: sum (`21`)
- `x3031`: negated sum (`-21`, `xFFEB`) via `STI`
- `x3032`: negative element count (`2`)
- `x3033`: copied sum (`21`) via `STR`

## Technical overview

### Components

The VM has two main pieces:

- `Memory` stores `[u16; 65,536]`, indexed by 16-bit address.
- `Cpu` holds the registers and runs the instruction loop.

```text
src/
├── main.rs          CLI entry point
├── lib.rs
├── memory/mod.rs    Memory array and program loader
├── cpu/mod.rs       Registers, condition flags, PC_START
└── lc3/mod.rs       Fetch-decode-execute loop
```

### Memory

LC-3 instructions are 16 bits wide, so memory is an array of `u16` values rather
than bytes. Program binaries are still byte streams on disk; `set_program`
reads pairs of bytes and converts each pair to one word:

```rust
u16::from_be_bytes([pair[0], pair[1]])
```

This is big-endian, matching the LC-3 object format. The program is loaded at
`PC_START` (`x3000`), the start of user memory:

```text
0x0000 ┌──────────────────────────┐
       │ system / trap vectors    │
0x3000 ├──────────────────────────┤
       │ loaded program           │
       │ ...                      │
0xFFFF └──────────────────────────┘
```

The loader checks that the file has an even number of bytes and that the
program fits in memory, returning an error instead of panicking.

### Registers and condition flags

`Registers` contains `r0` through `r7`, plus two special-purpose registers:

- `pc` stores the address of the next instruction, initialized to `PC_START`.
- `cond` stores the result of the last ALU operation.

Condition flags are stored as bit values:

```rust
pub enum Condition {
    POS = 1 << 0, // 001
    ZRO = 1 << 1, // 010
    NEG = 1 << 2, // 100
}
```

After an operation writes a register, `update_r_condition_reg` interprets that
value as a signed `i16` and sets `cond` to `POS`, `ZRO`, or `NEG`.

### Instruction encoding and decoding

Each instruction is a 16-bit word. The top four bits are the opcode:

```text
 15 14 13 12 | 11 10 9 | 8 7 6 | 5 | 4 3 2 1 0
 └─────┬────┘ └───┬───┘ └──┬──┘ └┬┘ └────┬───┘
     opcode       fields    ...    immediate / register
```

For example, `ADD R0, R0, #5` is `0001 000 000 1 00101` (`0x1025`):

- `instruction >> 12` extracts the opcode (`0x1`).
- `(instruction >> 9) & 0x7` extracts the destination register `DR`.
- `(instruction >> 6) & 0x7` extracts the first source register `SR1`.
- `(instruction >> 5) & 0x1` selects immediate or register mode.
- `instruction & 0x1F` extracts the 5-bit immediate.

Decoding uses shifts and masks on the `u16`, so it does not depend on the host
machine's endianness.

### Sign extension

Immediate fields are shorter than 16 bits. Negative values must be extended
with leading ones rather than zeros, otherwise `#-2` would be read as a large
positive number:

```rust
fn sign_extend(value: u16, bits: u16) -> u16 {
    let shift = 16 - bits;
    (((value << shift) as i16) >> shift) as u16
}
```

### Execution loop

`Lc3::run` repeats three steps:

```rust
loop {
    let pc = self.cpu.registers.pc;
    let instruction = self.memory.get_word(pc as usize);
    self.cpu.registers.pc = pc.wrapping_add(1);

    match instruction >> 12 {
        0x1 => self.add(instruction),
        0x5 => self.and(instruction),
        0xF if instruction & 0xFF == 0x25 => return Ok(()), // HALT
        _ => return Err(...),
    }
}
```

- Fetch reads the word at `PC`, then increments `PC` so offsets are relative to
  the next instruction.
- Decode extracts the opcode with `instruction >> 12`.
- Execute matches the opcode and updates registers and condition flags.

### Implemented instructions

| Opcode | Instruction | Notes |
| :---: | :--- | :--- |
| `0x1` | `ADD` | Register and immediate modes |
| `0x5` | `AND` | Register and immediate modes |
| `0xF` | `TRAP x25` | `HALT`, returns from `run` |

Any other opcode returns an error with the opcode and the `PC` where it was
found. New instructions can be added by extending the match in `run`.
