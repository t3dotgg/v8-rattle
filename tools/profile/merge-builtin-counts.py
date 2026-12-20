#!/usr/bin/env python3
"""merge-builtin-counts.py OUT LOG[:WEIGHT]...: adds the block counts of several --turbo-profiling-output files of one d8, as input for get_hints.py.

V8's combine_hints.py only keeps the branch hints. The counts of blocks and builtins, by which V8 orders both, would be lost.
"""
import sys

blocks, order, rest = {}, [], []
seen = set()
for arg in sys.argv[2:]:
    path, _, weight = arg.partition(":")
    weight = float(weight or 1)
    for line in open(path):
        fields = line.rstrip("\n").split("\t")
        if fields[0] == "block":
            key = (fields[1], int(fields[2]))
            if key not in blocks:
                blocks[key] = 0
                order.append(key)
            blocks[key] += int(int(fields[3]) * weight)
        elif line not in seen:  # hashes and hints are the same in all logs of one d8
            seen.add(line)
            rest.append(line)
hashes = {}
for line in rest:
    fields = line.rstrip("\n").split("\t")
    if fields[0] == "builtin_hash" and hashes.setdefault(fields[1], fields[2]) != fields[2]:
        sys.exit(f"the logs come from different builds: {fields[1]}")
with open(sys.argv[1], "w") as out:
    for name, block in order:
        out.write(f"block\t{name}\t{block}\t{blocks[name, block]}\n")
    out.writelines(rest)
print(f"{len(order)} blocks, {len(hashes)} builtins, {len(rest) - len(hashes)} branches")
