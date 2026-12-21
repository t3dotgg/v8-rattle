#!/usr/bin/env python3
"""names.py pack PROFILE NAMES... OUT          a profile that says functions by name, from one with ids, and lines `ID NAME`
names.py unpack PACKED CRATE PROFILE ORDER [embed]
                                               the same with the ids of the crate in this folder: the compiler's part, and the order for tools/layout. With `embed` for
                                               the library that programs in C++ use: what that has in another form (tools/port/join.py) gets the counts of ours
names.py list CRATE                            lines `ID NAME` for all functions and methods of a crate
names.py check PACKED CRATE                    says if this crate, from which the profile is, gives other numbers than the compiler did: then names are lost.
                                               With the `v8.rts` that the compiler made of the crate in place of a profile: the same for all its functions

The compiler knows a function by a hash of its path. The path of a method has the number of its `impl` block among all of the same type in the file, `impl-Scanner-6::Next`, so one more
block before it gives another id to each method that follows. A build with other arguments, or a small change of the translator, would lose a third of the profile that way. So the
packed file has names, and each build looks up the numbers that its own source has. That is the block's place in the text, except where a body calls a macro that
may write an item, or a constant calls any macro: Rattle expands such a block early, and it comes after all others. The rules of `rt::local!` had the word `type` for some hours, which was enough,
and so was a macro `table!` of the crate that writes a static: `rt::table!` has the same name.

A packed file begins with a line `n NAME` for each function. The other lines (README.md) have the number of such a line, from 0, in place of an id.
"""
import bisect, concurrent.futures, functools, os, re, subprocess, sys

crate_name = 'v8'
KEPT = 'gen', 'test'  # folders whose name is a word of Rust: the module is `gen_`
of_library = '::of_library'  # `embed/src/api/api.rs` is this module in the one of `src/api/api.rs`
head = re.compile(r'^(?:unsafe )?impl\b|^    (?:pub(?:\([a-z]+\))? )?(?:const )?(?:unsafe )?(?:extern "C" )?fn (\w+)|^(?:pub(?:\([a-z]+\))? )?(?:const )?(?:unsafe )?(?:extern "C" )?fn (\w+)', re.M)
function = re.compile(r'(?P<module>.*)::(?P<name>\w+)(?P<rest>)')
# Rattle expands macros outside of functions' bodies early, too, as in `pub const kSize: usize = offset_of!(..)`, so the blocks with such constants come after all others.
later = re.compile(r'^    (?:pub(?:\([a-z]+\))? )?const (?!fn |unsafe )(?:[^;]|;(?!\n))*?\w![(\[{]', re.M)
# A source tree has the text of all programs, that of some behind a line like `#[cfg(feature = "unittests")]`. These are the features of d8 and of the library (build.json).
features = {False: {'base', 'v8', 'shell', 'd8'}, True: {'base', 'v8', 'library', 'wasm_api', 'libv8.so'}}
condition = re.compile(r'#\[cfg\((not\()?feature = "([^"]+)"\)+\]\n(?: *#\[.*\n)*\Z')
# The compiler's rule for a body that may get an item from a macro (resolve/src/macros/bodies.rt, syntax/expand/src/writers.rt).
here = os.path.dirname(os.path.realpath(__file__))
of_items = {'enum', 'impl', 'macro_rules', 'mod', 'static', 'struct', 'trait', 'type', 'use'}
bracket = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*(?s:.*?)\*/|[()\[\]{}]')
token = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*(?s:.*?)\*/|\w+|!=|\S')
call = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*(?s:.*?)\*/|\b(\w+)!\s*[(\[{]')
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


def tokens_at(text, at):
    """What is in the brackets that start there."""
    depth = 0
    for it in bracket.finditer(text, at):
        depth += (it[0] in '([{') - (it[0] in ')]}')
        if not depth:
            return [it for it in token.findall(text, at + 1, it.start()) if not it.startswith(('//', '/*'))]
    return []


def starts_item(tokens):
    return any(before == '$' and after == '!' or it in of_items and before != '$' or it == 'const' and before not in ('*', 'raw') and after != '{' or it == 'fn' and after != '('
               or it == 'include_str' and after == '!' for before, it, after in zip(['', *tokens], tokens, [*tokens[1:], '']))


def macros(path):
    with open(path) as f:
        text = f.read()
    is_ours = path.startswith(f'{here}/')
    # Only rustc has that feature.
    return [(it[3], tokens_at(text, it.end() - 1)) for it in re.finditer(r'(#\[cfg\(feature = "no_alias_rules"\)\]\s*)?(#\[macro_export\]\s*)?macro_rules!\s*(\w+)\s*[({]', text)
            if not it[1] and (it[2] or not is_ours)] if 'macro_rules!' in text else []


@functools.cache
def writers(crate):
    """The macros that may write an item. Rattle knows a macro by its name alone, so one that writes none is among them if another one with its name does."""
    rt = next(filter(os.path.isdir, (f'{here}/../../{it}' for it in ('crates/rt', 'rt'))), '')
    paths = [f'{at}/{it}' for root in (crate, rt) for at, _, files in os.walk(root, followlinks=True) for it in files if it.endswith('.rs')]
    with concurrent.futures.ProcessPoolExecutor(os.cpu_count()) as pool:
        all = [it for found in pool.map(macros, paths, chunksize=32) for it in found]
    found = {'thread_local'} | {name for name, own in all if starts_item(own)}
    while more := {name for name, own in all if name not in found and not found.isdisjoint(own)}:
        found |= more
    return found


def methods(path, writers, for_library):
    """The methods of a source file: {(block without a number, name): number}, and its functions."""
    with open(path) as f:
        text = f.read()

    def is_there(at):
        it = condition.search(text, max(at - 200, 0), at)
        return not it or (it[2] in features[for_library]) != bool(it[1])

    def may_write(start, end):
        return any(it[1] in writers or starts_item(tokens_at(text, it.end() - 1)) for it in call.finditer(text, start, end) if it[1])
    blocks, functions, end = [], [], 0  # of each block its name, whether it comes later, and its functions
    for it in head.finditer(text):
        if it[1]:
            if it.start() < end:  # else it's one of a trait
                blocks[-1][2].append(it[1])
        elif it[2]:
            functions.append(it[2])
        elif not is_there(it.start()):
            end = 0
        else:
            line = text.find('\n', it.start())
            end = line if text[line - 1] == '}' else text.find('\n}', it.start())
            blocks.append((block_name(text[it.start():text.index('{', it.start())]), any(is_there(it.start()) for it in later.finditer(text, it.start(), end)) or may_write(it.start(), end), []))
    counts, found = {}, {}
    for name, _, own in sorted(blocks, key=lambda it: it[1]):
        number = counts[name] = counts.get(name, 0) + 1
        for it in own:
            found.setdefault((name, it), number)
    return found, functions


@functools.cache
def placed(crate):
    """The modules of the crate's root that have a file elsewhere, `#[path = "src/roots/static_roots.rs"]`: {name: file}."""
    if not os.path.exists(root := f'{crate}/{crate_name}.rs'):
        return {}
    with open(root) as f:
        return {name: f'{crate}/{path}' for path, name in re.findall(r'#\[path = "([^"]+)"\]\s*pub mod (\w+);', f.read()) if not path.endswith('/mod.rs')}


def file_of(module, crate):
    if module.endswith(of_library):
        path = file_of(module.removesuffix(of_library), crate)
        return path and next(filter(os.path.exists, [f'{crate}/embed/{os.path.relpath(path, crate)}']), None)
    parts = module.split('::')[1:]
    if parts[0] in placed(crate):
        return placed(crate)[parts[0]]
    for names in parts, [it.removesuffix('_') for it in parts]:  # `gen_` is the module of a folder `gen`
        for path in f'{crate}/{"/".join(names)}.rs', f'{crate}/{"/".join(names)}/mod.rs':
            if os.path.exists(path):
                return path


class Places:
    """Where the items of a module may be. A crate for several programs (docs/notes/tree.md) has copies of templates that only some of them need in folders of
    their own, as `src/copies/lib/deque.rs`, and the crate of one program has all of them in `lib/deque.rs`."""

    def __init__(self, crate, for_library):
        self.copies, self.for_library = {}, for_library
        for at, folders, files in os.walk(crate, followlinks=True):
            if at == crate and 'embed' in folders:
                folders.remove('embed')
            parts = [f'{it}_' if it in KEPT else it for it in os.path.relpath(at, crate).split('/')]
            if 'copies' in parts:
                for it in sorted(files):
                    self.copies.setdefault(it.removesuffix('.rs'), []).append('::'.join([crate_name, *parts, it.removesuffix('.rs')]))

    def of(self, module):
        above, is_copy, rest = module.partition('::copies::')
        others = [f'{crate_name}::{rest}', f'{above}::{rest}'] if is_copy else []
        found = [module, *others, *self.copies.get(module.rsplit('::', 1)[1], ())]
        return [place for it in found for place in (it + of_library, it)] if self.for_library else found


def with_number(block, number):
    return block if number == 1 else f'{block}-{number}'


def read_all(paths, crate, for_library=False):
    paths, read_one = sorted(paths, key=os.path.getsize, reverse=True), functools.partial(methods, writers=writers(crate), for_library=for_library)
    with concurrent.futures.ProcessPoolExecutor(os.cpu_count()) as pool:
        return dict(zip(paths, pool.map(read_one, paths, chunksize=4)))


def current(names, crate, for_library=False):
    """The same names with the modules and the numbers that they have in this crate."""
    parts = [method.fullmatch(it) or function.fullmatch(it) for it in names]
    all_places = Places(crate, for_library)
    places = {module: all_places.of(module) for module in {it['module'] for it in parts if it} if '::' in module}
    files = {place: file_of(place, crate) for them in places.values() for place in them}
    known = read_all({it for it in files.values() if it}, crate, for_library)
    result, moved = [], 0
    for name, it in zip(names, parts):
        for place in places.get(it['module'], ()) if it else ():
            found, functions = known.get(files[place], ({}, ()))
            if it.re is method and (number := found.get((it['block'], it['name']))):
                new = f"{place}::{with_number(it['block'], number)}::{it['name']}{it['rest']}"
            elif it.re is function and it['name'] in functions:
                new = f"{place}::{it['name']}{it['rest']}"
            else:
                continue
            moved += new != name
            name = new
            break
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


def read(packed):
    """The lines of a packed file, and how many of them are names."""
    if packed.endswith('.zst'):
        lines = subprocess.run(['zstd', '-dc', packed], stdout=subprocess.PIPE, text=True, check=True).stdout.splitlines()
    else:
        with open(packed) as f:
            lines = f.read().splitlines()
    return lines, next((i for i, it in enumerate(lines) if it[:2] != 'n '), len(lines))


def all_in(object):
    """The names of all functions in what the compiler made. Each has its length in front, in one byte or two."""
    with open(object, 'rb') as f:
        data = f.read()
    for it in re.finditer(rb'v8::(?:[\w-]+::)*[\w-]+', data):
        at = it.start()
        before, size = data[at - 2:at]
        size = size << 7 | before & 127 if before & 128 and size < 8 else size
        if re.fullmatch(rb'(?:[\w-]+::)+[\w#-]+', name := data[at:at + size]):
            yield name.decode()


def check(packed, crate):
    if packed.endswith('.rts'):
        old = sorted(set(all_in(packed)))
        count = len(old)
    else:
        lines, count = read(packed)
        old = [it[2:] for it in lines[:count]]
    new, moved = current(old, crate)
    first = next((f'{a} is {b} here' for a, b in zip(old, new) if a != b), '')
    if moved > count // 100:
        return f'WARNING: {moved} of {count} functions in {os.path.basename(packed)} get another name in the crate that it is from ({first}), so a build loses their counts. ' \
               'This program numbers blocks in another way than the compiler does.'
    return f'{moved} of {count} functions get another name in the same crate' + f': {first}' * bool(moved)


def unpack(packed, crate, profile, order, for_library=False):
    lines, count = read(packed)
    if not count:  # from a round of make.py, for the same crate
        for path, kinds in (profile, 'cf'), (order, 'ow'):
            with open(path, 'w') as f:
                f.writelines(it + '\n' for it in lines if it[0] in kinds)
        return ''
    names, moved = current([it[2:] for it in lines[:count]], crate, for_library)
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
    return f'{count} functions, {moved} of them are in another block or module now'


def all_names(crate):
    paths = {f'{at}/{it}' for at, _, files in os.walk(crate, followlinks=True) for it in files if it.endswith('.rs') and not at.startswith(f'{crate}/embed')}
    of_root = {path: name for name, path in placed(crate).items()}
    for path, (found, functions) in read_all(paths, crate).items():
        first, *rest = [of_root[path]] if path in of_root else os.path.relpath(path, crate).removesuffix('.rs').removesuffix('/mod').split('/')
        module = '::'.join([crate_name, f'{first}_' if first in KEPT and rest else first, *rest]).removesuffix('::main')
        for name in functions:
            yield f'{module}::{name}'
        for (block, name), number in found.items():
            yield f'{module}::{with_number(block, number)}::{name}'


def main():
    match sys.argv[1:]:
        case ['pack', profile, *names, out] if names:
            print(pack(profile, names, out))
        case ['unpack', packed, crate, profile, order, *more] if more in ([], ['embed']):
            print(unpack(packed, crate, profile, order, bool(more)))
        case ['check', packed, crate]:
            print(check(packed, crate))
        case ['list', crate]:
            for name in all_names(crate):
                print(id_of(name), name)
        case _:
            sys.exit(__doc__)


if __name__ == '__main__':
    main()
