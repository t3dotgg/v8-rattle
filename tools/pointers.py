"""pointers.py: makes the list small that a finished program reads at each start to set the addresses in its variables. build.py calls it after `rattle link`.

  python3 tools/pointers.py PROGRAM                            does it to a program by hand
  python3 tools/pointers.py --constants v8=FOLDER rt=FOLDER    prints which statics of these crates never change, for tools/layout

Rattle's `_start` goes over a list with 24 bytes for each address in a variable (place, a word that nobody reads, value) and writes `base + value`. d8 has
60,000 of them: 1.4 MB to read and 230 pages to write, one page fault for each. With this, the values stand in the variables themselves, what is left to do
is one addition for each, and the list is a map of bits (rt/native/pointers.c, which also gets all of these pages with one call of the kernel).
The program still can lie anywhere, and the addresses are set at the same moment. If tools/layout has put the variables behind the constants, what is before
them is read-only from then on.

It changes a file that the linker has finished, so it looks at each byte of the loop first, and fails if anything isn't what it was in the version that
we know.
"""
import mmap, os, re, struct, sys

# lea rbx,[base]; lea rsi,[list]; lea rdi,[end]; next: cmp rsi,rdi; je done; mov rax,[rsi]; mov rcx,[rsi+16]; add rax,rbx; add rcx,rbx; mov [rax],rcx; add rsi,24; jmp next
LOOP = re.compile(rb'\x48\x8d\x1d(....)\x48\x8d\x35(....)\x48\x8d\x3d(....)\x48\x3b\xf7\x0f\x84\x19\0\0\0\x48\x8b\x06\x48\x8b\x4e\x10\x48\x03\xc3\x48\x03\xcb'
                  rb'\x48\x89\x08\x48\x83\xc6\x18\xe9\xde\xff\xff\xff', re.S)
CALLED = b'rt_pointers'
VARIABLES = b'layout::variables'


def pack(program):
    """Says what it did. Raises ValueError if it can't."""
    with open(program, 'r+b') as f, mmap.mmap(f.fileno(), 0) as it:
        def word(at, form):
            return struct.unpack_from('<' + form, it, at)

        if it[:6] != b'\x7fELF\2\1':
            raise ValueError(f'{program} is no program')
        loads = []
        segments, each, count = *word(32, 'Q'), *word(54, 'H'), *word(56, 'H')
        for at in range(segments, segments + each * count, each):
            kind, flags, offset, address, _, size, _, _ = word(at, 'IIQQQQQQ')
            if kind == 1 and size:
                loads.append((address, size, offset, flags))

        def place(address):
            """Where it is in the file."""
            for start, size, offset, _ in loads:
                if start <= address < start + size:
                    return address - start + offset
            raise ValueError(f'{program}: no segment has {address:x}')

        found = [m for start, size, offset, flags in loads if flags & 1 for m in LOOP.finditer(it, offset, offset + size)]
        if len(found) != 1:
            raise ValueError(f"{program}: {len(found)} times the loop over the addresses, not once. Has Rattle's `_start` changed? tools/pointers.py knows an old one")
        loop = found[0].start()
        at = next(start + loop - offset for start, size, offset, _ in loads if offset <= loop < offset + size)  # its address
        base, first, last = (at + 7 * (i + 1) + struct.unpack('<i', found[0][i + 1])[0] for i in range(3))
        entries = [(base + where, base + value) for where, _, value in struct.iter_unpack('<QQQ', it[place(first):place(first) + last - first])]
        entries.sort()
        if not entries:
            return 'no addresses in variables'

        # The variables get the values, as if the program lay at 0.
        data = next((start, size, offset) for start, size, offset, flags in loads if start <= entries[0][0] < start + size)
        low, high = data[0], data[0] + data[1]
        for (where, value), after in zip(entries, [*entries[1:], (high, 0)]):
            if where % 8 or where + 8 > min(after[0], high):
                raise ValueError(f'{program}: an address at {where:x}, which is odd, twice there or outside of the variables')
            struct.pack_into('<Q', it, where - low + data[2], value)

        packed = relr([where for where, _ in entries])
        if len(packed) * 8 > last - first:
            raise ValueError(f'{program}: the new list is larger than the old one')
        start = place(first)
        it[start:start + last - first] = struct.pack(f'<{len(packed)}Q', *packed).ljust(last - first, b'\0')

        # The new code: lea rdi,[0]; lea rsi,[list]; lea rdx,[its end]; lea rcx,[the first page]; mov r8d,size; lea r9,[where the variables begin, or the first page
        # again if nobody knows]; call rt_pointers; jmp behind the old loop
        page = entries[0][0] & -4096
        variables = max(page, symbol(it, VARIABLES) or 0)
        if variables % 4096 or variables >= high:
            raise ValueError(f'{program}: the variables begin at {variables:x}, which is no page of theirs')
        size = (entries[-1][0] + 8 + 4095 & -4096) - page
        code = b''
        for opcode, target in (b'\x48\x8d\x3d', 0), (b'\x48\x8d\x35', first), (b'\x48\x8d\x15', first + len(packed) * 8), (b'\x48\x8d\x0d', page):
            code += opcode + struct.pack('<i', target - (at + len(code) + 7))
        code += b'\x41\xb8' + struct.pack('<I', size)
        code += b'\x4c\x8d\x0d' + struct.pack('<i', variables - (at + len(code) + 7))
        called = symbol(it, CALLED)
        if not called:
            raise ValueError(f"{program}: no function `{CALLED.decode()}` in the program's image (rt/native/pointers.c)")
        code += b'\xe8' + struct.pack('<i', called - (at + len(code) + 5))
        length = found[0].end() - loop
        code += b'\xeb' + struct.pack('<b', length - len(code) - 2)
        it[loop:loop + length] = code.ljust(length, b'\xcc')
        it.flush()
        return (f'{len(entries)} addresses in {size >> 12} pages, {variables - page >> 12} of them read-only from then on, their list '
                f'{(last - first) / 1e6:.2f} -> {len(packed) * 8 / 1e6:.3f} MB')


# `static NAME: rt::Const<T>`, also with more alignment than T has
STATIC = re.compile(r'(?m)^[ \t]*(?:pub(?:\([^)\n]*\))? )?static (mut )?(\w+): ((?:rt::)?(?:Aligned<rt::Align\w+<\(\)>, rt::)?Const(?:Words)?<)?')
# A module that has another name than its file
RENAMED = re.compile(r'(?m)^[ \t]*#\[path = "([^"\n]+)"\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)\n]*\))? )?mod (\w+);')


def constants(crates):
    """What the source of some crates, {name: folder}, says of their statics, for `layout apply --constants`: `+ MODULE NAME` if each one of this name in the
    module's file is a constant, else `-`. A constant is what C++ takes for one, so it is never written once the program has its addresses (rt::Const in
    rt/global.rs)."""
    found, renamed = {}, {}
    for crate, top in crates.items():
        def module(path):
            """What it is called if its name is its file's. The crate itself is in NAME.rs or lib.rs."""
            path = os.path.relpath(path, top)[:-3]
            return crate if path in (crate, 'lib') else f'{crate}::' + path.replace('/', '::').removesuffix('::mod')

        for folder, folders, files in os.walk(top, followlinks=True):
            folders.sort()
            for name in sorted(files):
                if name.endswith('.rs'):
                    it = module(f'{folder}/{name}')
                    with open(f'{folder}/{name}', encoding='utf-8') as f:
                        text = f.read()
                    for is_mut, name, constant in STATIC.findall(text):
                        found[it, name] = found.get((it, name), True) and bool(constant) and not is_mut
                    for path, name in RENAMED.findall(text):
                        renamed.setdefault(module(f'{folder}/{path}'), []).append(f'{it}::{name}')
    # Such a module takes those along that are below it: gen/mod.rs is `gen_`.
    for (it, name), constant in list(found.items()):
        words = it.split('::')
        for n in range(2, len(words) + 1):
            for other in renamed.get('::'.join(words[:n]), []):
                found.setdefault(('::'.join([other, *words[n:]]), name), constant)
    return ''.join(f'{"+" if it else "-"} {module} {name}\n' for (module, name), it in found.items())


def relr(places):
    """The list in ELF's form RELR: an even word is a place, and each bit but the lowest of an odd word stands for one of the next 63 words."""
    out, i = [], 0
    while i < len(places):
        out.append(places[i])
        behind = places[i] + 8
        i += 1
        while True:
            bits = 0
            while i < len(places) and places[i] < behind + 63 * 8:
                bits |= 2 << (places[i] - behind) // 8
                i += 1
            if not bits:
                break
            out.append(bits | 1)
            behind += 63 * 8
    return out


def symbol(it, name):
    """An address, from the program's table of symbols, or None."""
    sections, each, count = *struct.unpack_from('<Q', it, 40), *struct.unpack_from('<H', it, 58), *struct.unpack_from('<H', it, 60)
    headers = [struct.unpack_from('<IIQQQQIIQQ', it, sections + each * i) for i in range(count)]
    for _, kind, _, _, offset, size, link, _, _, _ in headers:
        if kind != 2:
            continue
        names = headers[link][4]
        text = it.find(b'\0' + name + b'\0', names, names + headers[link][5]) + 1 - names
        for at in range(offset, offset + size, 24) if text else ():
            if struct.unpack_from('<I', it, at)[0] == text:
                return struct.unpack_from('<Q', it, at + 8)[0]
    return None


if __name__ == '__main__':
    if sys.argv[1] == '--constants':
        sys.stdout.write(constants(dict(it.split('=', 1) for it in sys.argv[2:])))
    else:
        print(pack(sys.argv[1]))
