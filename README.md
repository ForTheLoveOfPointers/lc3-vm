<p align="center">
  <img src="assets/banner.svg" alt="LC-3 VM — A hand-written LC-3 virtual machine in Rust" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024_Edition-orange?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/ISA-LC--3-yellow?style=flat-square" alt="LC-3 ISA">
  <img src="https://img.shields.io/badge/status-in_progress-blue?style=flat-square" alt="Status: in progress">
  <img src="https://img.shields.io/badge/architecture-16--bit-informational?style=flat-square" alt="16-bit architecture">
</p>

<br>

A small, hand-written **LC-3 virtual machine** in Rust — built from scratch to stay sharp on systems programming, instruction decoding, and clean Rust design. Programs are assembled to raw big-endian 16-bit words and executed by a fetch–decode–execute loop over a flat 65,536-word memory space.

<br>

<p align="center">
  <img src="assets/architecture.svg" alt="Architecture diagram: program binary loads into memory, CPU fetches, decodes and executes instructions" width="100%">
</p>

## ✨ Highlights

- **Hand-written core** — no emulator crates or frameworks; every bitfield, flag, and memory access is implemented directly.
- **Simple memory model** — a flat `[u16; 65,536]` address space with big-endian program loading.
- **Clean CPU abstraction** — eight general-purpose registers plus `PC` and `COND`, with indexed access and automatic condition-flag updates.
- **Robust loading** — validates file I/O, odd byte counts, and memory bounds, returning readable errors instead of panicking.
- **Extensible scaffold** — a clear `match`-based decode loop ready for additional opcodes.

## 🚀 Quick Start

```bash
git clone <your-repo-url>
cd vm

# Run the included sample LC-3 binary
cargo run -- --program program/main.lc3
# => 200 OK
```

The bundled `program/main.lc3` is a real compiled LC-3 program:

```asm
.ORIG x3000
    AND  R0, R0, #0     ; x5020 — clear R0
    ADD  R0, R0, #5     ; x1025 — R0 = 5
    ADD  R0, R0, #-2    ; x103E — R0 = 3
    TRAP x25            ; xF025 — HALT
.END
```

## 🧭 Project Layout

```text
src/
├── main.rs          # CLI entry point (clap)
├── lib.rs           # Library root
├── memory/
│   └── mod.rs       # Memory array + big-endian program loader
├── cpu/
│   └── mod.rs       # Registers, condition flags, PC_START
└── lc3/
    └── mod.rs       # Fetch–decode–execute loop
program/
└── main.lc3         # Sample compiled LC-3 binary
assets/              # Diagrams used in this README
```

## ⚙️ Current Instruction Set

| Opcode | Mnemonic | Status |
| :---: | :--- | :---: |
| `0x1` | `ADD` (register & immediate) | ✅ |
| `0x5` | `AND` (register & immediate) | ✅ |
| `0xF` | `TRAP x25` (`HALT`) | ✅ |
| others | `BR`, `NOT`, `LD`, `ST`, `LDR`, `STR`, `JMP`, `LEA`, `TRAP` routines | 🔜 |

Unsupported opcodes return a descriptive error including the opcode and program counter, making the VM easy to extend incrementally.

## 🔧 Design Notes

- **Big-endian words** — two program bytes are combined with `u16::from_be_bytes`, matching the LC-3 object format. Instruction decoding uses shifts and masks, so it is host-endianness independent.
- **Program origin** — binaries load at `PC_START` (`x3000`), the standard LC-3 user-program address.
- **Condition flags** — `update_r_condition_reg` sets `N/Z/P` from the written register's signed value after each ALU operation.
- **Error handling** — the loader maps I/O failures to `String` errors, validates even length and bounds, and the executor reports unsupported instructions instead of silently continuing.

## 🗺️ Roadmap

- [ ] Complete memory operations: `LD`, `ST`, `LDR`, `STR`, `LEA`
- [ ] Branches and jumps: `BR`, `JMP`, `RET`
- [ ] Logic: `NOT`
- [ ] Full `TRAP` routines (`GETC`, `OUT`, `PUTS`, `IN`, `HALT`)
- [ ] Assembler tooling and richer sample programs

---

<p align="center"><em>Built by hand, one instruction at a time.</em></p>
