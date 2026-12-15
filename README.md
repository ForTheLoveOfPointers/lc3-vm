# LC-3 VM

A small LC-3 virtual machine written in Rust. It loads a compiled LC-3 binary
into a 65,536-word memory array and executes instructions with a
fetch-decode-execute loop.

## Building and running

```bash
cargo run -- --program program/main.lc3
```

The included `program/main.lc3` is a compiled real-time snake game. Its LC-3
assembly source is `program/src/snake.asm`:

- `W`, `A`, `S`, `D` change the snake's direction up, left, down, and right.
- `Q` quits the game.
- Eating food grows the snake; reaching length 64 wins.
- Hitting a wall or the snake's body ends the game.

The snake moves continuously on a fixed delay loop, about 300 ms per tick in
release builds. Each tick polls one key
with non-blocking `GETC_NB` (`TRAP x26`), so keys are read without pressing
Enter, then moves and redraws the 16x12 board using ANSI clear-screen output.
The source can be reassembled with:

```bash
python3 program/src/assemble.py program/src/snake.asm program/main.lc3
```

```bash
printf 'q' | cargo run -- --program program/main.lc3
```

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

`Lc3::run` fetches, decodes, and executes one instruction per iteration. `PC` is
incremented with `checked_add`, and all PC-relative and base-plus-offset
addresses are computed with checked arithmetic. Invalid addresses, reserved
opcodes, and unsupported trap vectors return an error with the offending `PC`.

### Implemented instructions

| Opcode | Instruction |
| :---: | :--- |
| `0x0` | `BR`, `BRn`, `BRz`, `BRp`, `BRnz`, `BRnp`, `BRzp`, `BRnzp` |
| `0x1` | `ADD` |
| `0x2` | `LD` |
| `0x3` | `ST` |
| `0x4` | `JSR`, `JSRR` |
| `0x5` | `AND` |
| `0x6` | `LDR` |
| `0x7` | `STR` |
| `0x8` | `RTI` |
| `0x9` | `NOT` |
| `0xA` | `LDI` |
| `0xB` | `STI` |
| `0xC` | `JMP`, `RET` |
| `0xE` | `LEA` |
| `0xF` | `TRAP x20` (`GETC`), `x21` (`OUT`), `x22` (`PUTS`), `x23` (`IN`), `x24` (`PUTSP`), `x25` (`HALT`), `x26` (`GETC_NB`) |

Opcode `0xD` is reserved and returns an error.

`GETC_NB` (`TRAP x26`) is a non-blocking extension to the standard traps. It
returns `0` in `R0` with the `Z` condition flag set when no input is available.
When input is available, it reads one byte, stores it in `R0`, and updates the
condition flags. When standard input is a terminal, the first `GETC_NB` call
switches it to noncanonical, no-echo mode so keys are read without Enter; the
original terminal settings are restored when execution ends.

## AI DISCLOSURE

AI was used only in the following places:

- `program/`: writing the LC-3 assembly source, the assembling script, and
  compiling the assembly into `program/main.lc3`.
- `tests/`: writing all testing code.
- `README.md`: writing the README as a whole.

All other code in this repository, including `src/`, was written by a human.
