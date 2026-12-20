#!/bin/bash
# make.sh SOURCE: builds the recording compiler and the tool `frames` on a box, about 4 minutes with 16 processors. See README.md.
#
# SOURCE is compiler-src.tar.zst: Rattle's own tree with build/compiler and the image of its libraries. Both programs are only for looking at machine code.
# What we ship, the stock compiler builds. If both are there already, made from the same, this does nothing.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source=$(realpath "$1") out=$HOME/rattle/recording rattle=$HOME/rattle/now/build/rattle
made=$(cat "$here"/{make.sh,storages.py,taken.rs} "$rattle" | sha256sum)
[ "$made" != "$(cat "$out/made" 2> /dev/null)" ] || exit 0
rm -rf ~/recording-tree "$out/made"
mkdir -p ~/recording-tree "$out/build"
cd ~/recording-tree
tar --zstd -xf "$source"
rm -r compiler/backend/hooks
cp -r tools/frames/hooks compiler/backend/
python3 "$here/storages.py"
RUN_UNDER=env tools/profile/build.sh "$rattle" build/recording -O3 --profile compiler/cli/rattle/profile.txt > ~/recording.log 2>&1 || { grep -v ^note ~/recording.log | tail -30; exit 1; }
cp build/recording/rattle "$out/build/rattle"
for it in bazel library; do ln -sfn "$HOME/rattle/rattle-src/rattle/$it" "$out/$it"; done

# The tool. Its crates are the compiler's.
tool=tools/frames/cli:frames
(
  source bootstrap/steps.sh
  export RUN_UNDER=env
  mkdir -p build/frames
  compile "$rattle" build/frames "$tool" bodies
  for it in $(crates "$tool"); do
    optimize_crate "$rattle" build/frames "$it" -O3 &
  done
  wait
  link "$rattle" build/frames frames
) > ~/frames.log 2>&1 || { grep -v ^note ~/frames.log | tail -30; exit 1; }
cp build/frames/frames "$out/build/frames"
ls -la "$out/build"
rm -rf ~/recording-tree
echo "$made" > "$out/made"
