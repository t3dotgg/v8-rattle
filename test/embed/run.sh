#!/bin/bash
# Do programs in C++ that use V8's API do the same with our libv8.so as with V8's own? The programs are those of this folder. Each is made twice, the second time
# with an `operator new` of its own (own_new.cpp).
#
#   run.sh FOLDER [NAME...]           FOLDER is what tools/embed/pack.py makes for users. The programs are compiled and linked with nothing else, and have to print
#                                     what expected/NAME.txt has
#   run.sh --write FOLDER [NAME...]   writes these files, if FOLDER has V8's own library
#
# WITH: another such folder. The programs are made with the first one, and run with the library of this one, as if somebody had put it there afterwards.
# CXX: the compiler. TO: where the programs go (default: ~/embed/programs). It leaves them there, with what they print.
# MORE: more options for the compiler. With MORE=-fsanitize=address ASAN_OPTIONS=allocator_may_return_null=1 the programs have to print the same, and nothing leaks.
# AS=plugin: the programs are made as shared libraries, and a program that knows nothing of V8 loads them (plugin.c).
set -euo pipefail
here=$(dirname "$(realpath "$0")") writes= to=${TO:-~/embed/programs} clang=${CXX:-~/v8/third_party/llvm-build/Release+Asserts/bin/clang++}
[ -x "$clang" ] || clang=clang++
[ "$1" = --write ] && { writes=1; shift; }
folder=$(realpath "$1") with=$(realpath "${WITH:-$1}")
shift
runs=()
[ $# -gt 0 ] || set -- $(cd "$here" && ls *.cc | sed 's/\.cc$//')
rm -rf "$to"
mkdir -p "$to"
cp "$with"/share/* "$to/"  # V8 looks for them beside the program
export PKG_CONFIG_PATH=$folder/lib/pkgconfig TZ=UTC LC_ALL=en_US.UTF-8
eval "compile=($(pkg-config --cflags v8))"
eval "link=(-fuse-ld=lld $(pkg-config --libs v8))"
[ "$folder" = "$with" ] || export LD_LIBRARY_PATH=$with/lib
if [ "${AS:-}" = plugin ]; then
  "$clang" -x c -O1 "$here/plugin.c" -o "$to/plugin"
  compile+=(-fPIC -shared) runs=(./plugin)
fi

make_one() {  # NAME PROGRAM FILE...
  local name=$1 program=$2
  shift 2
  "$clang" "${compile[@]}" -O1 -g0 ${MORE:-} "$here/$name.cc" "$@" -o "$to/$program" "${link[@]}" 2> "$to/$program.errors" ||
    { echo "$program does not compile:"; grep -E "error|undefined" "$to/$program.errors" | head -"${ERRORS:-12}"; }
}
for it in "$@"; do make_one "$it" "$it" & make_one "$it" "$it.own_new" "$here/own_new.cpp" & done
wait

bad=0
for name in "$@"; do
  for it in "$name" "$name.own_new"; do
    expected=$here/expected/$name.txt said=$to/$it.txt code=0
    [ -e "$to/$it" ] || { bad=$((bad + 1)); continue; }
    { (cd "$to" && timeout "${LIMIT:-120}" "${runs[@]}" "./$it" > "$said" 2>&1) || code=$?; } 2> /dev/null
    echo "exit $code" >> "$said"
    if [ -n "$writes" ] && [ "$it" = "$name" ]; then mkdir -p "$here/expected" && cp "$said" "$expected"; fi
    if cmp -s "$expected" "$said"; then echo "same: $it, $(wc -l < "$said") lines, $(tail -1 "$said")"; else
      echo "DIFFERENT: $it"
      diff "$expected" "$said" | head -"${LINES_OF:-12}" | cut -c1-300 || true
      bad=$((bad + 1))
    fi
  done
done
exit $((bad > 0))
