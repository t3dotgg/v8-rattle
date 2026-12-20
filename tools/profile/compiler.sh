#!/bin/bash
# compiler.sh counting|recording RATTLE TO: builds one of two compilers that only look at programs, and puts it into the folder TO. 2 minutes and 30 GB of memory on 16 CPUs.
#
#   counting    Rattle's compiler with counting.patch. The programs that it makes count how often each of their blocks runs, for a new profile (README.md).
#               build.py looks for it in ~/rattle/counting, or where $RATTLE_COUNTING says
#   recording   Rattle's compiler with tools/frames/storages.py. It makes the same machine code as without, and says what lies in the frame of each function, for `./build.py --frames`.
#               build.py looks for it in ~/rattle/recording, or where $RATTLE_RECORDING says
#
# RATTLE is the folder `rattle` of a checkout after its bootstrap.sh. That one takes hours, and what it has made is used here. What others get is never made by these two.
set -euo pipefail
[ $# = 3 ] && [[ $1 =~ ^(counting|recording)$ ]] || { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd) kind=$1 rattle=$(realpath "$2") image=build/cargo/x86_64-unknown-linux-musl/release/image
for it in build/rattle build/compiler $image; do
  [ -e "$rattle/$it" ] || { echo "compiler.sh: $rattle has no $it, which its bootstrap.sh makes" >&2; exit 1; }
done
mkdir -p "$3/build"
to=$(cd "$3" && pwd)
copy=$(mktemp -d -p "$to")
trap 'rm -rf "$copy"' EXIT
tar -C "$rattle" --exclude=./build --exclude=./tests --exclude=./examples -cf - . | tar -C "$copy" -xf -
mkdir -p "$copy/build" "$copy/$(dirname $image)"
cp -r "$rattle/build/compiler" "$copy/build/"
cp "$rattle/$image" "$copy/$image"
cd "$copy"
if [ $kind = counting ]; then
  patch -p1 -s < "$here/counting.patch"
else
  rm -r compiler/backend/hooks
  cp -r tools/frames/hooks compiler/backend/
  python3 "$here/../frames/storages.py"
fi
# The script wants a sandbox for the compiler that it runs. Here that is the one that compiles everything else as well.
RUN_UNDER=env tools/profile/build.sh "$rattle/build/rattle" build/$kind -O3 --profile compiler/cli/rattle/profile.txt > "$to/log" 2>&1 ||
  { grep -v ^note "$to/log" | tail -30 >&2; exit 1; }
cp build/$kind/rattle "$to/build/rattle"
for it in bazel library; do ln -sfn "$rattle/$it" "$to/$it"; done
echo "$to/build/rattle"
