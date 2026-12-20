// glibc finds no file for an address in a static program, so V8's report of a crash (src/base/debug/stack_trace_posix.cc) had only addresses, which nobody can
// use after this run. `backtrace_symbols` and `backtrace_symbols_fd` print what glibc's print in stock's d8, `d8(+0x1234567)[0x7f..]`: with the first number,
// addr2line finds the function.
//
// `rt_warm_up_backtrace` is what V8 does when it starts, so that the first `backtrace` of a program isn't that of a crash: glibc loads libgcc then, and gets memory.
// V8 walks its whole stack for that. A program with glibc in it has nothing to load, and the walk reads 750 KB of the tables that tools/layout/unwind.rs writes.
#define _GNU_SOURCE
#include <execinfo.h>
#ifdef RT_LIBRARY  // `backtrace_symbols` is that of the program that loads the library
void rt_warm_up_backtrace(void) {
    void *frame;
    backtrace(&frame, 1);
}
#else
void rt_warm_up_backtrace(void) {}

#include <errno.h>
#include <link.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/uio.h>

struct place {
    uintptr_t address, base;    // `base`: how far the file's own addresses are from those here
    const char *file;
};

static int is_here(struct dl_phdr_info *object, size_t size, void *found) {
    (void)size;
    struct place *place = found;
    for (int i = 0; i < object->dlpi_phnum; i++) {
        const ElfW(Phdr) *it = &object->dlpi_phdr[i];
        if (it->p_type != PT_LOAD || place->address - object->dlpi_addr - it->p_vaddr >= it->p_memsz) continue;
        place->base = object->dlpi_addr;
        place->file = *object->dlpi_name ? object->dlpi_name : program_invocation_name;
        return 1;
    }
    return 0;
}

static struct place place_of(const void *address) {
    struct place it = {(uintptr_t)address, 0, NULL};
    dl_iterate_phdr(is_here, &it);  // the unwinder has called it already for this address
    return it;
}

static struct iovec text(const char *it) { return (struct iovec){(void *)it, strlen(it)}; }

static struct iovec number(char room[16], uintptr_t it) {
    char *at = room + 16;
    do *--at = "0123456789abcdef"[it & 15];
    while (it >>= 4);
    return (struct iovec){at, (size_t)(room + 16 - at)};
}

// A handler of signals calls it: no malloc and no stdio.
void backtrace_symbols_fd(void *const *addresses, int count, int file) {
    for (int i = 0; i < count; i++) {
        struct place it = place_of(addresses[i]);
        char offset[16], address[16];
        struct iovec line[] = {text(it.file ? it.file : ""), text("(+0x"), number(offset, it.address - it.base), text(")"), text("[0x"), number(address, it.address), text("]\n")};
        int first = it.file ? 0 : 4;
        if (writev(file, line + first, 7 - first) < 0) return;
    }
}

// One block of memory, which the caller frees: the lines' addresses, and the lines behind them.
char **backtrace_symbols(void *const *addresses, int count) {
    size_t size = (size_t)count * sizeof(char *);
    for (int i = 0; i < count; i++) {
        struct place it = place_of(addresses[i]);
        size += (it.file ? strlen(it.file) : 0) + sizeof "(+0x0123456789abcdef) [0x0123456789abcdef]";
    }
    char **lines = malloc(size);
    if (!lines) return NULL;
    char *at = (char *)(lines + count);
    for (int i = 0; i < count; i++) {
        struct place it = place_of(addresses[i]);
        lines[i] = at;
        if (it.file) at += sprintf(at, "%s(+%#lx) ", it.file, it.address - it.base);
        at += sprintf(at, "[%#lx]", it.address) + 1;
    }
    return lines;
}
#endif
