#!/usr/bin/env python3
"""pack.py TO [--dev] [--out FOLDER] [--clang FOLDER]: a folder with all that a program in C++ needs to use V8, for a machine that has nothing of this tree.

`./build.py libv8.so` makes the library. --dev, --out and --clang are as there. TO will have:

  include/            V8's headers, and WebAssembly's for C and C++. v8-gn.h says how the library was made
  include/c++/        those of the C++ library that V8 comes with
  lib/                libv8.so, which needs nothing but libc and libgcc_s, and that C++ library for the program: libc++.a and libc++abi.a
  lib/pkgconfig/v8.pc the options for clang, for any place where the folder is
  share/              icudtl.dat and snapshot_blob.bin, which the program gives to V8

README.md says how a program is built with it. `test/embed/run.sh TO` tries it with some."""
import argparse, json, os, shutil, subprocess, sys

source = os.path.dirname(os.path.dirname(os.path.dirname(os.path.realpath(__file__))))


def copy(path, to):
    os.makedirs(os.path.dirname(to), exist_ok=True)
    shutil.copyfile(path, to)


def main():
    if not sys.argv[1:] or '-h' in sys.argv or '--help' in sys.argv:
        sys.exit(__doc__)
    p = argparse.ArgumentParser(usage=__doc__)
    p.add_argument('to')
    p.add_argument('--dev', action='store_true')
    p.add_argument('--out', default=f'{source}/out')
    p.add_argument('--clang', default=os.environ.get('CLANG') or os.path.dirname(os.path.dirname(os.path.realpath(shutil.which('clang') or 'clang'))))
    given = p.parse_args()
    to, made, work = os.path.abspath(given.to), f'{given.out}/{"dev" if given.dev else "release"}', os.path.abspath(f'{given.out}/work/third_party')
    if os.path.exists(to):
        sys.exit(f'{to} is there already')
    if not os.path.exists(f'{made}/libv8.so'):
        sys.exit(f'{made} has no libv8.so: ./build.py libv8.so{" --dev" * given.dev}')
    # In V8's folder each of our modules is beside the header that it comes from. In libc++'s some headers have no ending.
    for folder, place in ('include', ''), ('gen/include', ''), ('third_party/libc++/src/include', 'c++/'), ('third_party/libc++abi/src/include', 'c++/'), ('buildtools/third_party/libc++', 'c++/'):
        for at, _, names in os.walk(f'{source}/{folder}'):
            for it in names:
                if it.endswith(('.h', '.modulemap', '.inc')) or place and '.' not in it:
                    copy(f'{at}/{it}', os.path.normpath(f'{to}/include/{place}{os.path.relpath(at, f"{source}/{folder}")}/{it}'))
    for it in 'wasm.h', 'wasm.hh':
        copy(f'{source}/third_party/wasm-api/{it}', f'{to}/include/{it}')
    copy(f'{source}/LICENSE', f'{to}/LICENSE')
    copy(f'{source}/tools/embed/v8.pc', f'{to}/lib/pkgconfig/v8.pc')
    copy(f'{made}/libv8.so', f'{to}/lib/libv8.so')
    os.chmod(f'{to}/lib/libv8.so', 0o755)
    for it in 'icudtl.dat', 'snapshot_blob.bin':
        copy(f'{made}/{it}', f'{to}/share/{it}')
    with open(f'{source}/third_party/libraries.json') as f:
        groups = json.load(f)['groups']
    for it in 'libc++', 'libc++abi':  # build.py says where the objects are
        objects = [f'{work}/{n}/{file.replace("/", "_")}.o' for n, group in enumerate(groups) if group['library'] == f'third_party/{it}' for file in group['files']]
        subprocess.run([f'{given.clang}/bin/llvm-ar', 'rcs', f'{to}/lib/{it}.a', *objects], check=True)


main()
