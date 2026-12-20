// For direct.rs, which numbers them, and what of the C++ library may be missing.
#include <malloc.h>
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

// `operator new(size, std::nothrow)`. PartitionAlloc's gives null where its malloc ends the program: V8 frees memory then, and tries again.
extern void *_ZnwmRKSt9nothrow_t(size_t, const void *) __attribute__((weak));
extern void *_ZnwmSt11align_val_tRKSt9nothrow_t(size_t, size_t, const void *) __attribute__((weak));

static void *new_nothrow(size_t size) {
    return _ZnwmRKSt9nothrow_t ? _ZnwmRKSt9nothrow_t(size, "") : malloc(size);
}

static void *new_aligned_nothrow(size_t size, size_t align) {
    void *room;
    if (_ZnwmSt11align_val_tRKSt9nothrow_t) return _ZnwmSt11align_val_tRKSt9nothrow_t(size, align, "");
    return posix_memalign(&room, align < sizeof(void *) ? sizeof(void *) : align, size) ? NULL : room;
}

// `operator new` and `operator delete`. In a program they are malloc and free. A library that a program loads finds that one's malloc and free, but perhaps operators
// only in itself: then these are two heaps, and what other code of the library has made with one operator has to go to the other.
#ifdef RT_LIBRARY
extern void *_Znwm(size_t), *_ZnwmSt11align_val_t(size_t, size_t);
extern void _ZdlPv(void *), _ZdlPvSt11align_val_t(void *, size_t);
extern void *_Znam(size_t), *_ZnamSt11align_val_t(size_t, size_t);
extern void *_ZnamRKSt9nothrow_t(size_t, const void *), *_ZnamSt11align_val_tRKSt9nothrow_t(size_t, size_t, const void *);
extern void _ZdaPv(void *), _ZdaPvSt11align_val_t(void *, size_t);
#define new _Znwm
#define new_aligned _ZnwmSt11align_val_t
#define delete _ZdlPv
#define delete_aligned _ZdlPvSt11align_val_t
#define new_array _Znam
#define new_array_aligned _ZnamSt11align_val_t
#define delete_array _ZdaPv
#define delete_array_aligned _ZdaPvSt11align_val_t
static void *new_array_nothrow(size_t size) { return _ZnamRKSt9nothrow_t(size, ""); }
static void *new_array_aligned_nothrow(size_t size, size_t align) { return _ZnamSt11align_val_tRKSt9nothrow_t(size, align, ""); }
#else
static void *new_aligned(size_t size, size_t align) {
    void *room;
    return posix_memalign(&room, align < sizeof(void *) ? sizeof(void *) : align, size ? size : 1) ? NULL : room;
}
// alloc.rs looks at what `new` and `new_aligned` give. For arrays it doesn't, since a library's operators end the program themselves.
static void *new_array(size_t size) {
    void *room = malloc(size);
    if (!room) __builtin_trap();
    return room;
}
static void *new_array_aligned(size_t size, size_t align) {
    void *room = new_aligned(size, align);
    if (!room) __builtin_trap();
    return room;
}
#define new malloc
#define delete free
#define delete_aligned free
#define new_array_nothrow new_nothrow
#define new_array_aligned_nothrow new_aligned_nothrow
#define delete_array free
#define delete_array_aligned free
#endif

static double of_bits(uint64_t bits) {
    double x;
    memcpy(&x, &bits, sizeof x);
    return x;
}

static uint64_t to_bits(double x) {
    uint64_t bits;
    memcpy(&bits, &x, sizeof bits);
    return bits;
}

static uint64_t pow_of_bits(uint64_t x, uint64_t y) { return to_bits(pow(of_bits(x), of_bits(y))); }
static uint64_t fmod_of_bits(uint64_t x, uint64_t y) { return to_bits(fmod(of_bits(x), of_bits(y))); }

const void *rt_direct_functions(void) {
    static void *const functions[] = {
        (void *)malloc, (void *)calloc, (void *)realloc, (void *)free, (void *)new_nothrow, (void *)new_aligned_nothrow,
        (void *)memcpy, (void *)memmove, (void *)memset, (void *)memcmp, (void *)memchr, (void *)strlen,
        (void *)pow_of_bits, (void *)fmod_of_bits, (void *)new, (void *)new_aligned, (void *)delete, (void *)delete_aligned,
        (void *)malloc_usable_size, (void *)new_array, (void *)new_array_aligned, (void *)new_array_nothrow, (void *)new_array_aligned_nothrow,
        (void *)delete_array, (void *)delete_array_aligned,
    };
    return functions;
}

// Calls what the program has given to `std::set_terminate`. V8 builds libc++abi so that it says nothing if that is missing.
extern void _ZSt9terminatev(void) __attribute__((weak));

_Noreturn void rt_terminate(void) {
    if (_ZSt9terminatev) _ZSt9terminatev();
    abort();
}
