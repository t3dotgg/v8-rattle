// What a program does with its variables that hold addresses, before its first line of Rattle runs.
#include <stddef.h>
#include <stdint.h>
#include <sys/mman.h>
#include <sys/syscall.h>

// The program can lie anywhere in memory, so each start adds its place to all addresses in its variables: 60,000 in d8. Rattle's linker writes a list of 24
// bytes for each and a loop that reads them. tools/pointers.py makes a list of bits of it, a hundredth as large, in the form that ELF calls RELR,
// and puts a call of this function where the loop was. (Nothing in the image refers to it, so `retain`.)
//
// `base` is where the program lies. `list` has an even word for the place of an address, and after it odd words, which say with 63 bits each which of the
// next 63 words are addresses. `data`, `size`: the pages that hold them, nearly all of which get written. One call makes them all present in a third of the
// time that a page fault for each takes, and where the kernel can't (before Linux 5.14) the faults come as ever.
__attribute__((used, retain)) void rt_pointers(uintptr_t base, const uint64_t *list, const uint64_t *end, void *data, size_t size);

void rt_pointers(uintptr_t base, const uint64_t *list, const uint64_t *end, void *data, size_t size) {
#ifndef MADV_POPULATE_WRITE
#define MADV_POPULATE_WRITE 23
#endif
    long result;
    __asm__ volatile("syscall" : "=a"(result) : "a"(SYS_madvise), "D"(data), "S"(size), "d"(MADV_POPULATE_WRITE) : "rcx", "r11", "memory");
    uint64_t *next = 0;
    for (; list != end; list++) {
        uint64_t word = *list;
        if (word & 1) {
            // From one to the next that is set: about every second one is, and a branch for each would be guessed wrong half of the time.
            for (word >>= 1; word; word &= word - 1) next[__builtin_ctzll(word)] += base;
            next += 63;
        } else {
            next = (uint64_t *)(base + word);
            *next++ += base;
        }
    }
}
