// The rest of what heap.S begins: all names under which C and C++ know `malloc`, and memory for the time before the program has begun.
#define _GNU_SOURCE
#include <errno.h>
#include <malloc.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>

enum { PAGE = 4096, ALIGN = 16 };

void *rt_early_malloc(size_t);
void rt_early_free(void *);
void *rt_early_calloc(size_t, size_t);
void *rt_early_realloc(void *, size_t);
void *rt_early_rt_aligned(size_t, size_t);
size_t rt_early_malloc_usable_size(void *);
// Where the doors go: at first to the functions below, then to those of rt/heap.rs.
__attribute__((visibility("hidden"))) void *rt_heap[6] = {
    (void *)rt_early_malloc, (void *)rt_early_free, (void *)rt_early_calloc, (void *)rt_early_realloc, (void *)rt_early_rt_aligned, (void *)rt_early_malloc_usable_size,
};
void **rt_heap_functions(void) { return rt_heap; }
void rt_thread_begins(size_t stack_size); // thread.c

void *rt_aligned(size_t size, size_t align);

// ------------------------------------------------------------------------------------------------- before the program

// C calls `malloc` before `main`, for the constructors of its variables. Such a block looks like a large one of rt/heap.rs: it begins up to `BEFORE` bytes behind the start
// of a segment, with the same words in front. `align` is 0 there, which says that nobody can free it: it is a few KB in all. (V8 wants all of the first 4 GB for itself,
// so they can't be known by an address there.)
enum { SEGMENT = 2 << 20, BEFORE = 4096 };
struct large {
    char *start;
    size_t whole, align, size;
};

static void *early(size_t size, size_t align) {
    static atomic_flag is_busy = ATOMIC_FLAG_INIT;
    static uintptr_t next, last, end; // the next block's place, the last where one may begin, and the end of the memory
    if (align < ALIGN) align = ALIGN;
    if (size > 1u << 30 || align > BEFORE) return NULL;
    while (atomic_flag_test_and_set_explicit(&is_busy, memory_order_acquire));
    void *block = NULL;
    uintptr_t at = (next + sizeof(struct large) + align - 1) & -align;
    if (at > last || at + size > end) {
        const size_t room = (size + 4 * BEFORE + PAGE - 1) & -(size_t)PAGE;
        char *more = mmap(NULL, SEGMENT + room, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
        if (more == MAP_FAILED) goto done;
        char *segment = (char *)(((uintptr_t)more + SEGMENT - 1) & -(uintptr_t)SEGMENT);
        if (segment != more) munmap(more, segment - more);
        munmap(segment + room, more + SEGMENT - segment);
        next = (uintptr_t)segment;
        last = next + BEFORE;
        end = next + room;
        at = (next + sizeof(struct large) + align - 1) & -align;
    }
    next = at + size;
    block = (void *)at;
    ((struct large *)block)[-1] = (struct large){ .size = size };
done:
    atomic_flag_clear_explicit(&is_busy, memory_order_release);
    return block;
}

// Whether the program has begun. Then C has started this thread, and it gets thread locals here, so that the door works. They are in the thread's static memory, which is there
// for as long as the thread is: libc still frees something after the last destructor.
static int begins(void) {
    static __thread int is_beginning;
    if (rt_heap[0] == (void *)rt_early_malloc || is_beginning) return 0;
    is_beginning = 1;
    rt_thread_begins(0);
    is_beginning = 0;
    return 1;
}

void *rt_early_malloc(size_t size) { return begins() ? malloc(size) : early(size, ALIGN); }
void rt_early_free(void *block) {
    if (begins()) free(block);
}
void *rt_early_calloc(size_t count, size_t size) {
    size_t all;
    return begins() ? calloc(count, size) : __builtin_mul_overflow(count, size, &all) ? NULL : early(all, ALIGN);
}
void *rt_early_rt_aligned(size_t size, size_t align) { return begins() ? rt_aligned(size, align) : early(size, align); }
size_t rt_early_malloc_usable_size(void *block) { return begins() ? malloc_usable_size(block) : block ? ((struct large *)block)[-1].size : 0; }
void *rt_early_realloc(void *block, size_t size) {
    if (begins()) return realloc(block, size);
    const size_t old = rt_early_malloc_usable_size(block);
    void *new = early(size, ALIGN);
    return new && old ? memcpy(new, block, old < size ? old : size) : new;
}

// ------------------------------------------------------------------------------------------------- the other names

static int is_power_of_2(size_t align) { return align && !(align & (align - 1)); }
int posix_memalign(void **block, size_t align, size_t size) {
    if (!is_power_of_2(align) || align < sizeof(void *)) return EINVAL;
    void *new = rt_aligned(size, align);
    return new ? *block = new, 0 : ENOMEM;
}
void *aligned_alloc(size_t align, size_t size) { return is_power_of_2(align) ? rt_aligned(size, align) : (errno = EINVAL, NULL); }
void *memalign(size_t align, size_t size) { return aligned_alloc(align, size); }
void *valloc(size_t size) { return rt_aligned(size, PAGE); }
void *pvalloc(size_t size) { return size > -(size_t)PAGE ? (errno = ENOMEM, NULL) : rt_aligned((size + PAGE - 1) & -(size_t)PAGE, PAGE); }
void cfree(void *block) { free(block); }

int __posix_memalign(void **, size_t, size_t) __attribute__((alias("posix_memalign")));
void *__libc_memalign(size_t, size_t) __attribute__((alias("memalign")));
void *__libc_valloc(size_t) __attribute__((alias("valloc")));
void *__libc_pvalloc(size_t) __attribute__((alias("pvalloc")));
void __libc_cfree(void *) __attribute__((alias("cfree")));
void *__libc_malloc(size_t size) { return malloc(size); }
void *__libc_calloc(size_t count, size_t size) { return calloc(count, size); }
void *__libc_realloc(void *block, size_t size) { return realloc(block, size); }
void __libc_free(void *block) { free(block); }

static void *or_end(void *block) {
    if (__builtin_expect(!block, 0)) __builtin_trap();
    return block;
}
// heap.rs ends the program for a larger one, but not with `std::nothrow`.
#define LARGEST (((size_t)2046 << 20) - 8)
#define NEW(name)                                                                                                                        \
    void *name##m(size_t size) { return or_end(malloc(size)); }                                                                          \
    void *name##mRKSt9nothrow_t(size_t size, const void *t) { return (void)t, size > LARGEST ? NULL : malloc(size); }                    \
    void *name##mSt11align_val_t(size_t size, size_t align) { return or_end(rt_aligned(size, align)); }                                  \
    void *name##mSt11align_val_tRKSt9nothrow_t(size_t size, size_t align, const void *t) {                                               \
        return (void)t, size > LARGEST ? NULL : rt_aligned(size, align);                                                                 \
    }
NEW(_Znw)
NEW(_Zna)
#define DELETE(name)                                                                                                                     \
    void name(void *block) { free(block); }                                                                                              \
    void name##m(void *block, size_t size) { (void)size, free(block); }                                                                  \
    void name##RKSt9nothrow_t(void *block, const void *t) { (void)t, free(block); }                                                      \
    void name##St11align_val_t(void *block, size_t align) { (void)align, free(block); }                                                  \
    void name##mSt11align_val_t(void *block, size_t size, size_t align) { (void)size, (void)align, free(block); }                        \
    void name##St11align_val_tRKSt9nothrow_t(void *block, size_t align, const void *t) { (void)align, (void)t, free(block); }
DELETE(_ZdlPv)
DELETE(_ZdaPv)
