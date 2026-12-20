// The start of a thread, for thread.rs.
#define _GNU_SOURCE
#include <limits.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdint.h>
#include <sys/mman.h>
#ifdef RT_LIBRARY
#include <dlfcn.h>
#include <stdlib.h>
#include <string.h>
#include <sys/auxv.h>
#endif

// What Rattle's runtime knows of a thread (compiler/backend/abi/ffi/hosted/src/enter.rt), as the value of a pthread key. For a thread that C started it
// makes one at the first call of an `extern "C" fn`, in a mapping with the thread's thread locals behind it, and as it doesn't know that thread's stack, it
// maps 8 MB for each such call to run on, also for the one that drops the thread locals at the end. That is most of what a short thread costs, and V8
// starts 45 before it runs anything. So threads that we start find both in their own static memory, and the record names their own stack, as the
// runtime does for its threads.
struct record {
    uintptr_t r14;              // the distance from a thread local's symbol to this thread's copy
    void *stack, *spare;        // `stack`: null, or the end of the stack that calls stay on, where a word has its limit
    size_t mapped;              // the size of the mapping, or 0: then the runtime unmaps nothing
    void *own_stack;
    uintptr_t open, unused, limit;
};
enum { PAGE = 4096, ROOM = 2 * PAGE, PUSHED = 1 };
static __thread struct {        // above the thread's stack, in glibc
    _Alignas(64) struct record record;
    char locals[ROOM];
} ours;
extern __thread uintptr_t rt_r14; // where stubs find r14 (machine_code.S)
extern void *__libc_stack_end;

static struct {
    _Atomic int state;
    pthread_key_t key;
    uintptr_t first_local;
} runtime;
enum { UNKNOWN, KNOWN, OTHERWISE }; // OTHERWISE: it isn't as we think, and all threads go the runtime's way

#ifdef RT_LIBRARY
// A library is called on threads that it didn't start, and on stacks that it can't know, as those of coroutines. V8 has to find its frames there, so no call
// may borrow a stack. One record does for all of them: a call stays where it is if the word that the record names lies above it, and that word is the lowest
// address which our functions may use, where 0 is no limit, as in C++. No stack is above the first thread's, and the kernel ends that one with 8 zeros.
static uint64_t *above_stacks;

static void find_end_of_stacks(void) {
    const char *file = (const char *)getauxval(AT_EXECFN);
    above_stacks = file ? (uint64_t *)(file + strlen(file) + 1) : 0;
    if (above_stacks && ((uintptr_t)above_stacks + 8) % PAGE == 0 && !*above_stacks) return;
    // Or the end of what the kernel tells a new process, which is above all that `main` calls: argc, argv, the environment, and pairs up to one of zeros.
    uintptr_t *at = (uintptr_t *)__libc_stack_end;
    at += *at + 2;
    while (*at) at++;
    for (at++; *at; at += 2) {}
    above_stacks = (uint64_t *)at;
}

// The first call on this thread. Gives its r14.
__attribute__((visibility("hidden"))) uintptr_t rt_adopt_thread(void) {
    ours.record.r14 = (uintptr_t)ours.locals - runtime.first_local;
    ours.record.stack = ours.record.own_stack = above_stacks;
    if (pthread_setspecific(runtime.key, &ours.record)) abort();
    return rt_r14 = ours.record.r14;
}

// The runtime asks this for a thread's record in each call of an `extern "C"` function, which may be the first one here on this thread, by a table of virtual
// functions. All other code of the library may ask it, too.
static void *(*look_up)(pthread_key_t);
__attribute__((visibility("hidden"))) void *rt_getspecific(pthread_key_t key) __asm__("pthread_getspecific");
void *rt_getspecific(pthread_key_t key) {
    // Ours is hidden, so this finds the C library's. RTLD_NEXT wouldn't if the program names the C library before this one.
    if (!look_up) look_up = (void *(*)(pthread_key_t))dlsym(RTLD_DEFAULT, "pthread_getspecific");
    void *value = look_up(key);
    if (value || key != runtime.key || atomic_load_explicit(&runtime.state, memory_order_acquire) != KNOWN) return value;
    rt_adopt_thread();
    return &ours.record;
}

// When the library is loaded, after the first call of an `extern "C"` function in it, which gave the address of a thread local. So the runtime has made a
// record, and from that we learn its key and where it thinks that the thread locals begin.
__attribute__((visibility("hidden"))) void rt_library_begins(uintptr_t local) {
    find_end_of_stacks();
    for (pthread_key_t key = 0; key < PTHREAD_KEYS_MAX; key++) {
        struct record *made = rt_getspecific(key);
        if (!made || (uintptr_t)made % PAGE || local - (uintptr_t)made - PAGE >= ROOM || made->mapped - PAGE > ROOM) continue;
        runtime.key = key;
        runtime.first_local = (uintptr_t)made + PAGE - made->r14;
        ours.record.spare = made->spare; // the stack that the call has borrowed
        munmap(made, made->mapped);
        rt_adopt_thread();
        atomic_store_explicit(&runtime.state, KNOWN, memory_order_release);
        return;
    }
    abort();
}
#endif

// Before a thread starts another: looks up what the runtime makes, by letting it make a second record for this thread, which Rattle started (the main thread
// is one). `prepare` is an `extern "C" fn` of Rattle that calls `prepare_thread` and gives a thread local's address.
void rt_look_at_runtime(uintptr_t (*prepare)(void)) {
    static atomic_flag is_busy = ATOMIC_FLAG_INIT;
    if (atomic_load_explicit(&runtime.state, memory_order_relaxed) != UNKNOWN || atomic_flag_test_and_set(&is_busy)) return;
    sigset_t all, before;
    sigfillset(&all);
    pthread_sigmask(SIG_SETMASK, &all, &before); // a handler would see the wrong thread locals
    uintptr_t here = (uintptr_t)__builtin_frame_address(0), end = (uintptr_t)__libc_stack_end, r14 = rt_r14;
    for (pthread_key_t key = 0; key < PTHREAD_KEYS_MAX && runtime.state == UNKNOWN; key++) {
        // The runtime marks a record on a stack by adding 1 to its address.
        void *value = pthread_getspecific(key);
        struct record *own = (struct record *)((uintptr_t)value - PUSHED), *made;
        if ((uintptr_t)own % 8 || (uintptr_t)own < here || (uintptr_t)own >= end) continue;
        pthread_setspecific(key, 0);
        uintptr_t local = prepare();
        made = pthread_getspecific(key);
        pthread_setspecific(key, value);
        rt_r14 = r14;
        if (!made || made == value) continue;
        uintptr_t first_local = (uintptr_t)made + PAGE - made->r14;
        if (made->stack || made->own_stack || made->open || made->mapped - PAGE > ROOM || local - (uintptr_t)made - PAGE >= ROOM || first_local % 64) {
            runtime.state = OTHERWISE;
            break;
        }
        runtime.key = key;
        runtime.first_local = first_local;
        atomic_store_explicit(&runtime.state, KNOWN, memory_order_release);
        // The stack that the call borrowed is kept for the next one.
        if (!own->spare) own->spare = made->spare;
        munmap(made, made->mapped);
    }
    pthread_sigmask(SIG_SETMASK, &before, 0);
    atomic_flag_clear(&is_busy);
}

// Lets calls of `extern "C"` functions stay on this thread's stack, of which `size` bytes end behind glibc's own data for the thread. The runtime takes what is
// up to 1 MB and 100 KB below the limit for the same stack, full, since it maps nothing there. glibc may have mapped another one, so our limit is above that,
// and a thread with a small stack goes the runtime's way.
static void name_stack(struct record *it, size_t size) {
    if (size < 4 << 20) return;
    it->limit = pthread_self() + PAGE - size + (3 << 19);
    it->stack = it->own_stack = &it->limit;
}

// The size of a new thread's stack.
size_t rt_stack_size(const pthread_attr_t *attributes) {
    static _Atomic size_t usual;
    size_t size = attributes ? 0 : atomic_load_explicit(&usual, memory_order_relaxed);
    if (!size) {
        pthread_attr_t fresh;
        if (!attributes) pthread_attr_init(&fresh);
        pthread_attr_getstacksize(attributes ? attributes : &fresh, &size);
        if (!attributes) atomic_store_explicit(&usual, size, memory_order_relaxed);
    }
    return size;
}

// Runs first on a new thread.
void rt_thread_begins(uintptr_t (*prepare)(void), size_t stack_size) {
#ifdef RT_LIBRARY
    rt_adopt_thread();
    return;
#endif
    if (atomic_load_explicit(&runtime.state, memory_order_acquire) == KNOWN) {
        ours.record.r14 = (uintptr_t)ours.locals - runtime.first_local;
        name_stack(&ours.record, stack_size);
        if (!pthread_setspecific(runtime.key, &ours.record)) {
            rt_r14 = ours.record.r14;
            return;
        }
    }
    prepare();
}

// What a new thread has to do. It copies this at once, so a few places are enough. They aren't from `malloc`, because the `free` would be the first thing
// that glibc's allocator hears of on the new thread, and it maps a whole arena for that.
struct beginning {
    atomic_flag taken;
    uintptr_t (*prepare)(void);
    size_t stack_size;
    void *(*start)(void *);
    void *argument;
};
static struct beginning beginnings[64];

static void *begin(void *given) {
    struct beginning *it = given;
    uintptr_t (*prepare)(void) = it->prepare;
    size_t stack_size = it->stack_size;
    void *(*start)(void *) = it->start;
    void *argument = it->argument;
    atomic_flag_clear_explicit(&it->taken, memory_order_release);
    rt_thread_begins(prepare, stack_size);
    return start(argument);
}

int rt_pthread_create(pthread_t *thread, const pthread_attr_t *attributes, uintptr_t (*prepare)(void), void *(*start)(void *), void *argument) {
    struct beginning *it = beginnings;
    while (atomic_flag_test_and_set_explicit(&it->taken, memory_order_acquire)) {
        if (++it == beginnings + sizeof beginnings / sizeof *beginnings) {
            it = beginnings;
            sched_yield();
        }
    }
    it->prepare = prepare;
    it->stack_size = rt_stack_size(attributes);
    it->start = start;
    it->argument = argument;
    rt_look_at_runtime(prepare);
    int error = pthread_create(thread, attributes, begin, it);
    if (error) atomic_flag_clear(&it->taken);
    return error;
}

void *rt_libc_stack_end(void) { return __libc_stack_end; }
