import pathlib
import re
import struct
import sys

NOARG = {"RET": 0xC1C0, "GETC": 0xF020, "OUT": 0xF021, "PUTS": 0xF022, "IN": 0xF023, "PUTSP": 0xF024, "HALT": 0xF025}
OPS = {"ADD", "AND", "BR", "JMP", "JSR", "JSRR", "LD", "LDR", "LDI", "LEA", "NOT", "ST", "STI", "STR", "TRAP", *NOARG}
BRANCH = {f"BR{s}": (0x0E00, 0x0E00) for s in ("", "N", "Z", "P", "NZ", "NP", "ZP", "NZP")}
for name in list(BRANCH):
    cond = 0x0E00 if name == "BR" else 0
    if "N" in name[2:]:
        cond |= 0x800
    if "Z" in name[2:]:
        cond |= 0x400
    if "P" in name[2:]:
        cond |= 0x200
    BRANCH[name] = cond
OPS |= set(BRANCH)


def number(token):
    token = token.strip()
    sign = 1
    if token.startswith("-"):
        sign = -1
        token = token[1:]
    elif token.startswith("+"):
        token = token[1:]
    low = token.lower()
    if low.startswith("x"):
        return sign * int(token[1:], 16)
    if low.startswith("0x"):
        return sign * int(token[2:], 16)
    if low.startswith("b"):
        return sign * int(token[1:], 2)
    if low.startswith("#"):
        token = token[1:]
    return sign * int(token, 10)


def is_number(token):
    token = token.strip()
    if token.startswith(("x", "X", "0x", "0X")):
        return True
    return bool(re.fullmatch(r"#?[+-]?\d+", token))


def split_args(text):
    return [x.strip() for x in text.replace(",", " ").split() if x.strip()]


def reg(token):
    m = re.fullmatch(r"[Rr]([0-7])", token.strip())
    if not m:
        raise ValueError(f"bad register {token}")
    return int(m.group(1))


def main():
    src = pathlib.Path(sys.argv[1])
    out = pathlib.Path(sys.argv[2])
    lines = src.read_text().splitlines()
    items = []
    labels = {}
    pc = None
    origin = None
    for lineno, raw in enumerate(lines, 1):
        line = raw.split(";", 1)[0].strip()
        if not line:
            continue
        if line.startswith("."):
            parts = line.split(None, 1)
            directive = parts[0].upper()
            arg = parts[1].strip() if len(parts) > 1 else ""
            if directive == ".ORIG":
                origin = number(arg)
                pc = origin
            elif directive == ".END":
                break
            elif directive == ".FILL":
                if pc is None:
                    raise ValueError(f"line {lineno}: data before .ORIG")
                items.append((pc, "FILL", arg, lineno))
                pc += 1
            elif directive == ".BLKW":
                n = number(arg)
                if n < 0:
                    raise ValueError(f"line {lineno}: negative .BLKW")
                items.append((pc, "BLKW", n, lineno))
                pc += n
            else:
                raise ValueError(f"line {lineno}: unknown directive {directive}")
            continue
        tokens = line.split(None, 1)
        label = None
        if tokens[0].upper() not in OPS:
            label = tokens[0]
            rest = tokens[1].strip() if len(tokens) > 1 else ""
            if not rest:
                if label in labels:
                    raise ValueError(f"line {lineno}: duplicate label {label}")
                if pc is None:
                    raise ValueError(f"line {lineno}: label before .ORIG")
                labels[label] = pc
                continue
        else:
            rest = line
        parts = rest.split(None, 1)
        op = parts[0].upper()
        args = parts[1].strip() if len(parts) > 1 else ""
        if label:
            if label in labels:
                raise ValueError(f"line {lineno}: duplicate label {label}")
            labels[label] = pc
        if pc is None:
            raise ValueError(f"line {lineno}: instruction before .ORIG")
        items.append((pc, op, args, lineno))
        pc += 1
    if origin is None:
        raise ValueError("missing .ORIG")

    def value(token, line):
        if is_number(token):
            return number(token)
        if token in labels:
            return labels[token]
        raise ValueError(f"line {line}: unknown symbol {token}")

    image = []
    for addr, kind, arg, lineno in items:
        if kind == "BLKW":
            image.extend([0] * arg)
            continue
        if kind == "FILL":
            w = value(arg, lineno)
            if not -32768 <= w <= 0xFFFF:
                raise ValueError(f"line {lineno}: .FILL out of range")
            image.append(w & 0xFFFF)
            continue
        if kind in NOARG:
            if arg:
                raise ValueError(f"line {lineno}: {kind} takes no operands")
            image.append(NOARG[kind])
            continue
        if kind in BRANCH:
            target = value(arg, lineno)
            off = target - (addr + 1)
            if not -256 <= off <= 255:
                raise ValueError(f"line {lineno}: branch out of range {off}")
            image.append(BRANCH[kind] | (off & 0x1FF))
            continue
        a = split_args(arg)
        try:
            if kind == "ADD" or kind == "AND":
                base = 0x1000 if kind == "ADD" else 0x5000
                if len(a) != 3:
                    raise ValueError("expected 3 operands")
                dr, sr1 = reg(a[0]), reg(a[1])
                if is_number(a[2]):
                    imm = number(a[2])
                    if not -16 <= imm <= 15:
                        raise ValueError("immediate out of range")
                    word = base | (dr << 9) | (sr1 << 6) | 0x20 | (imm & 0x1F)
                else:
                    word = base | (dr << 9) | (sr1 << 6) | reg(a[2])
            elif kind == "NOT":
                if len(a) != 2:
                    raise ValueError("expected 2 operands")
                word = 0x9000 | (reg(a[0]) << 9) | (reg(a[1]) << 6) | 0x3F
            elif kind == "JMP":
                word = 0xC000 | (reg(a[0]) << 6)
            elif kind == "JSR":
                target = value(a[0], lineno)
                off = target - (addr + 1)
                if not -1024 <= off <= 1023:
                    raise ValueError(f"JSR out of range {off}")
                word = 0x4800 | (off & 0x7FF)
            elif kind == "JSRR":
                word = 0x4000 | (reg(a[0]) << 6)
            elif kind in {"LD", "ST", "LDI", "STI", "LEA"}:
                base = {"LD": 0x2000, "ST": 0x3000, "LDI": 0xA000, "STI": 0xB000, "LEA": 0xE000}[kind]
                r = reg(a[0])
                target = value(a[1], lineno)
                off = target - (addr + 1)
                if not -256 <= off <= 255:
                    raise ValueError(f"line {lineno}: {kind} offset out of range {off}")
                word = base | (r << 9) | (off & 0x1FF)
            elif kind in {"LDR", "STR"}:
                base = 0x6000 if kind == "LDR" else 0x7000
                r, b = reg(a[0]), reg(a[1])
                off = value(a[2], lineno)
                if not -32 <= off <= 31:
                    raise ValueError("offset out of range")
                word = base | (r << 9) | (b << 6) | (off & 0x3F)
            elif kind == "TRAP":
                word = 0xF000 | (value(a[0], lineno) & 0xFF)
            else:
                raise ValueError(f"unknown opcode {kind}")
        except (ValueError, IndexError) as e:
            raise ValueError(f"line {lineno}: {e}") from e
        image.append(word & 0xFFFF)

    with out.open("wb") as f:
        for w in image:
            f.write(struct.pack(">H", w))
    print(f"{len(image)} words written to {out}")


if __name__ == "__main__":
    main()
