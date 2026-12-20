#!/usr/bin/env python3
"""names.py pack PROFILE NAMES... OUT          a profile that says functions by name, from one with ids, and lines `ID NAME`
names.py unpack PACKED CRATE PROFILE ORDER     the same with the ids of the crate in this folder: the compiler's part, and the order for tools/layout
names.py list CRATE                            lines `ID NAME` for all functions and methods of a crate

The compiler knows a function by a hash of its path. The path of a method has the number of its `impl` block among all of the same type in the file, `impl-Scanner-6::Next`, so one more
block before it gives another id to each method that follows. A build with other arguments, or a small change of the translator, would lose a third of the profile that way. So the
packed file has names, and each build looks up the numbers that its own source has.

A packed file begins with a line `n NAME` for each function. The other lines (README.md) have the number of such a line, from 0, in place of an id.
"""
import bisect, concurrent.futures, os, re, subprocess, sys

head = re.compile(r'^(?:unsafe )?impl\b|^    (?:pub(?:\([a-z]+\))? )?(?:const )?(?:unsafe )?(?:extern "C" )?fn (\w+)|^(?:pub(?:\([a-z]+\))? )?(?:const )?(?:unsafe )?(?:extern "C" )?fn (\w+)', re.M)
method = re.compile(r'(?P<module>.*?)::(?P<block>impl-[\w-]*?)(?:-\d+)?::(?P<name>\w+)(?P<rest>.*)')


def id_of(name):
    """The compiler's hash of a path (base/src/item.rt)."""
    it = 0xcbf29ce484222325
    for part in name.split('::'):
        for byte in part.encode() + b'\xff':
            it = (it ^ byte) * 0x100000001b3 & 0xffffffffffffffff
    return f'{it:016x}'


def block_name(header):
    """What the compiler calls an `impl` with this header, without its number (resolve/src/collect/impl_name.rt)."""
    header = re.split(r'\swhere\s', header[header.index('impl') + 4:])[0]
    if header.startswith('<'):
        depth = 0
        for i, it in enumerate(header):
            depth += (it == '<') - (it == '>' and header[i - 1] != '-')
            if not depth:
                break
        header = header[i + 1:]
    return 'impl' + ''.join('-' + it for it in re.findall(r'[A-Za-z0-9]\w*', header))


def methods(path):
    """The methods of a source file: {(block without a number, name): number}, and its functions."""
    with open(path) as f:
        text = f.read()
    found, functions, counts, block, number = {}, [], {}, None, 0
    for it in head.finditer(text):
        if it[1]:
            if block:
                found.setdefault((block, it[1]), number)
        elif it[2]:
            block = None
            functions.append(it[2])
        else:
            block = block_name(text[it.start():text.index('{', it.start())])
            number = counts[block] = counts.get(block, 0) + 1
    return found, functions


def file_of(module, crate):
    parts = module.split('::')[1:]
    for path in f'{crate}/{"/".join(parts)}.rs', f'{crate}/{"/".join(parts)}/mod.rs':
        if os.path.exists(path):
            return path


def with_number(block, number):
    return block if number == 1 else f'{block}-{number}'


def read_all(paths):
    paths = sorted(paths, key=os.path.getsize, reverse=True)
    with concurrent.futures.ProcessPoolExecutor(os.cpu_count()) as pool:
        return dict(zip(paths, pool.map(methods, paths, chunksize=4)))


def current(names, crate):
    """The same names with the numbers that the blocks have in this crate."""
    parts = [method.fullmatch(it) for it in names]
    files = {it: file_of(it, crate) for it in {it['module'] for it in parts if it}}
    known = read_all({it for it in files.values() if it})
    result, moved = [], 0
    for name, it in zip(names, parts):
        if it and files[it['module']]:
            number = known[files[it['module']]][0].get((it['block'], it['name']))
            if number:
                new = f"{it['module']}::{with_number(it['block'], number)}::{it['name']}{it['rest']}"
                moved += new != name
                name = new
        result.append(name)
    return result, moved


def pack(profile, name_files, out):
    names = {}
    for path in name_files:
        with open(path) as f:
            for line in f:
                number, name = line.rstrip('\n').split(' ', 1)
                names.setdefault(number, name)
    with open(profile) as f:
        lines = [it.rstrip('\n').split(' ') for it in f]
    used = set()
    for it in lines:
        used.update(it[1:3] if it[0] == 'c' else [it[1][1:] if it[0] in 'ow' else it[1]])
    # A generic function's instance has an id that its name doesn't tell.
    called = {it: names[it] if it in names and id_of(names[it]) == it else f'#{it}' for it in used}
    table = sorted(called.values())
    at = {it: str(bisect.bisect_left(table, name)) for it, name in called.items()}
    with open(out, 'w') as f:
        f.writelines(f'n {it}\n' for it in table)
        for it in lines:
            if it[0] == 'c':
                it[1:3] = at[it[1]], at[it[2]]
            elif it[0] == 'f':
                it[1] = at[it[1]]
                it[4:5] = []  # the name
            else:
                it[1] = f'{it[1][0]} {at[it[1][1:]]}'
            f.write(' '.join(it) + '\n')
    return f'{len(table)} functions, {sum(it[0] == "#" for it in table)} without a name'


def unpack(packed, crate, profile, order):
    if packed.endswith('.zst'):
        lines = subprocess.run(['zstd', '-dc', packed], stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
    else:
        with open(packed) as f:
            lines = f.read().splitlines()
    count = next((i for i, it in enumerate(lines) if it[:2] != 'n '), len(lines))
    if not count:  # from a round of make.py, for the same crate
        for path, kinds in (profile, 'cf'), (order, 'ow'):
            with open(path, 'w') as f:
                f.writelines(it + '\n' for it in lines if it[0] in kinds)
        return ''
    names, moved = current([it[2:] for it in lines[:count]], crate)
    ids = [it[1:] if it[0] == '#' else id_of(it) for it in names]
    with open(profile, 'w') as f, open(order, 'w') as g:
        for line in lines[count:]:
            it = line.split(' ')
            if it[0] == 'c':
                f.write(f'c {ids[int(it[1])]} {ids[int(it[2])]}\n')
            elif it[0] == 'f':
                name = [names[int(it[1])]] if len(it) > 4 else []
                f.write(' '.join(['f', ids[int(it[1])], *it[2:4], *name, *it[4:]]) + '\n')
            else:
                g.write(' '.join([it[0], it[1] + ids[int(it[2])], *it[3:]]) + '\n')
    return f'{count} functions, {moved} of them are in another block now'


def all_names(crate):
    paths = {f'{at}/{it}' for at, _, files in os.walk(crate) for it in files if it.endswith('.rs')}
    for path, (found, functions) in read_all(paths).items():
        module = '::'.join(['v8', *os.path.relpath(path, crate).removesuffix('.rs').removesuffix('/mod').split('/')]).removesuffix('::main')
        for name in functions:
            yield f'{module}::{name}'
        for (block, name), number in found.items():
            yield f'{module}::{with_number(block, number)}::{name}'


def main():
    match sys.argv[1:]:
        case ['pack', profile, *names, out] if names:
            print(pack(profile, names, out))
        case ['unpack', packed, crate, profile, order]:
            print(unpack(packed, crate, profile, order))
        case ['list', crate]:
            for name in all_names(crate):
                print(id_of(name), name)
        case _:
            sys.exit(__doc__)


if __name__ == '__main__':
    main()
