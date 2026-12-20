#!/usr/bin/env python3
"""Reads a program that a counting compiler has made, and the files with its counts. See README.md. From ts-rattle.

counts.py where PROGRAM               prints the counters' addresses, as the variable COUNTERS takes them
counts.py calls PROGRAM COUNTS...     prints the calls that ran often, as lines of a profile
counts.py functions PROGRAM COUNTS... prints how often each function's blocks ran, as lines of a profile
counts.py sums PROGRAM COUNTS...      writes the sums of the files, as words of 8 bytes: one for each counter
counts.py after PROGRAM COUNTS...     the same without what each program counts that only starts and ends (the files start-*)
counts.py names PROGRAM               prints the id and the name of each function
"""
import array
import collections
import mmap
import operator
import os
import struct
import sys

# What each part of the training set (train.py) counts, however long it ran: half is the two suites that our opponent's profile comes from, and half general programs.
WEIGHTS = {"jetstream3": 0.35, "octane": 0.15, "kraken": 0.1, "sunspider": 0.1, "perf": 0.15, "mjsunit": 0.1, "start": 0.05}
# The calls that get a line make up this share of all. The compiler inlines them if they cost less than 400.
HOT_CALLS = float(os.environ.get("HOT_CALLS", "0.97"))
CALLS_BY_SIZE = os.environ.get("CALLS_BY_SIZE", "no") == "yes"
SMALL = int(os.environ.get("SMALL", "40"))
MOST_CALLS = int(os.environ.get("MOST_CALLS", "20000"))
# The functions whose lines have marks, by which a changed function finds its counts again, make up this share of all runs.
MARKED = float(os.environ.get("MARKED", "0.999"))

PAGE = 4096
DIGITS = "0123456789abcdefghijklmnopqrstuvwxyz"


class Program:
    def __init__(self, path):
        with open(path, "rb") as file:
            self.bytes = mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ)
        start, = struct.unpack_from("<Q", self.bytes, 0x28)
        size, count = struct.unpack_from("<HH", self.bytes, 0x3A)
        self.sections = [struct.unpack_from("<IIQQQQIIQQ", self.bytes, start + i * size) for i in range(count)]
        # Only what the counting compiler has made has a table.
        self.table, self.start, self.end = self.find(b"counters::TABLE", b"counters::START", b"counters::END")
        # The counters are 16 bytes apart. The room before them and after them is two pages each.
        self.first = self.start[0] + self.start[1]
        self.low = self.first // PAGE * PAGE
        self.high = -(-self.end[0] // PAGE) * PAGE
        self.count = (self.end[0] - self.first) // 16

    def find(self, *wanted):
        found = {}
        for _, kind, _, _, at, size, link, _, _, _ in self.sections:
            if kind != 2:
                continue
            names = self.sections[link][4]
            texts = self.bytes[names:names + self.sections[link][5]]
            places = {}
            for it in wanted:
                if (place := texts.find(b"\0" + it + b"\0")) >= 0:
                    places[place + 1] = it
            for name, _, _, _, value, length in struct.iter_unpack("<IBBHQQ", self.bytes[at:at + size]):
                if name in places:
                    found[places[name]] = (value, length)
        return [found.get(it) for it in wanted]

    def sizes(self):
        """How many bytes of code each function has: {number: bytes}."""
        named = {line.split(" ", 5)[5]: line.split(" ", 2)[1] for line in self.lines() if line[0] == "f"}
        found = {}
        for _, kind, _, _, at, size, link, _, _, _ in self.sections:
            if kind != 2:
                continue
            names = self.sections[link][4]
            for name, about, _, _, _, length in struct.iter_unpack("<IBBHQQ", self.bytes[at:at + size]):
                if about & 15 == 2 and length:
                    text = self.bytes[names + name:self.bytes.find(b"\0", names + name)].decode()
                    if number := named.get(text):
                        found[number] = length
        return found

    def lines(self):
        address, size = self.table
        for _, kind, _, begin, at, length, _, _, _, _ in self.sections:
            if kind == 1 and begin <= address < begin + length:
                at += address - begin
                return self.bytes[at:at + size].decode().splitlines()
        raise SystemExit("counts.py: the table is in no section")

    def counts(self, paths, is_after=False):
        """One number for each counter: the sum of the files, each part of the training with its weight. What ran once in any of them isn't 0."""
        parts = self.parts(paths)
        if set(parts) - set(WEIGHTS):
            return [sum(them) for them in zip(*parts.values())]
        if is_after:
            starts = parts.pop("start")
            parts = {part: without_starts(own, starts) for part, own in parts.items()}
        totals = {part: max(sum(own), 1) for part, own in parts.items()}
        whole = sum(totals.values())
        result = [0] * self.count
        for part, own in parts.items():
            factor = WEIGHTS[part] * whole / totals[part]
            result = [before + -int(-it * factor // 1) if it else before for before, it in zip(result, own)]
        return result

    def parts(self, paths):
        """The sums of the files of each part of the training."""
        parts = {}
        for path in paths:
            words = array.array("Q")
            with open(path, "rb") as file:
                words.frombytes(file.read())
            begin = (self.first - self.low) // 8
            own = words[begin:begin + 2 * self.count:2]
            if len(own) != self.count:
                raise SystemExit(f"counts.py: {path} is from another program")
            part = os.path.basename(path).split("-")[0]
            parts[part] = list(map(operator.add, parts[part], own)) if part in parts else own
        return parts


def without_starts(own, starts):
    """What the programs of a part counted beyond what a program counts that only starts and ends."""
    # Most code that runs once in each start runs once in each program, so the most frequent number is how many programs there were.
    count = collections.Counter(filter(None, starts)).most_common(1)[0][0]
    programs = collections.Counter(it for it, at_start in zip(own, starts) if at_start == count).most_common(1)[0][0]
    # Some code of a start runs a little more or less often in each, such as what waits for a thread.
    return [it if not at_start else max(0, it - (at_start * programs * 3 // 2 + count) // count) for it, at_start in zip(own, starts)]


def functions(program, counts):
    """The functions that ran, the hottest first."""
    found, first = [], 0
    for line in program.lines():
        if line[0] != "f":
            continue
        _, number, shape, blocks, marks, name = line.split(" ", 5)
        own = counts[first:first + int(blocks)]
        first += int(blocks)
        while own and own[-1] == 0:
            own.pop()
        if own:
            found.append((sum(own), number, shape, own, marks, name.replace(" ", "_")))
    found.sort(key=lambda it: (-it[0], it[1]))

    everything, so_far = sum(it[0] for it in found), 0
    for runs, number, shape, own, marks, name in found:
        digits = "".join(DIGITS[min(it.bit_length(), 35)] for it in own)
        more = f" {name} {marks[:2 * len(own)]}" if so_far < everything * MARKED else ""
        so_far += runs
        print(f"f {number} {shape} {digits}{more}")


def calls(program, counts):
    """The calls that ran most often."""
    sums, caller = {}, None
    for line in program.lines():
        words = line.split(" ", 3)
        if words[0] == "f":
            caller = words[1]
        else:
            pair = (caller, words[1])
            sums[pair] = sums.get(pair, 0) + counts[int(words[2])]
    everything, so_far = sum(sums.values()), 0
    sizes = program.sizes() if CALLS_BY_SIZE else {}
    hottest = sorted(sums.items(), key=lambda it: (-it[1] / max(sizes.get(it[0][1], SMALL), SMALL), it[0]))
    for taken, ((caller, callee), runs) in enumerate(hottest):
        if taken >= MOST_CALLS or so_far >= everything * HOT_CALLS or not runs:
            break
        so_far += runs
        print(f"c {caller} {callee}")
    print(f"counts.py: {taken} calls of {len(sums)} are {so_far / max(everything, 1):.3f} of all {everything:,}", file=sys.stderr)


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("where", "calls", "functions", "sums", "after", "names"):
        sys.exit(__doc__)
    program = Program(sys.argv[2])
    if sys.argv[1] == "where":
        print(f"{program.low:x} {program.high:x}")
    elif sys.argv[1] == "names":
        for line in program.lines():
            if line[0] == "f":
                print(line.split(" ", 2)[1], line.split(" ", 5)[5].replace(" ", "_"))
    elif sys.argv[1] in ("sums", "after"):
        sys.stdout.buffer.write(array.array("Q", program.counts(sys.argv[3:], sys.argv[1] == "after")).tobytes())
    else:
        {"calls": calls, "functions": functions}[sys.argv[1]](program, program.counts(sys.argv[3:]))


if __name__ == "__main__":
    main()
