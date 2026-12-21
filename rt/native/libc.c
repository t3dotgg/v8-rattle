// What libc has as variables, which Rattle can't import, and for a library what an older libc lacks.
#define _GNU_SOURCE
#ifdef RT_LIBRARY
#include <sys/syscall.h>
#include <unistd.h>
#endif
#include <errno.h>
#include <stdio.h>

extern char **environ;

FILE *rt_stdin(void) { return stdin; }
FILE *rt_stdout(void) { return stdout; }
FILE *rt_stderr(void) { return stderr; }
char ***rt_environ(void) { return &environ; }
const char *rt_program_invocation_name(void) { return program_invocation_name; }

#ifdef RT_LIBRARY
// A library goes into programs on other systems, so it is linked with an old C library if there is one (V8's sysroot, a Debian 11 from which all that is newer than
// glibc 2.26 is hidden). Our own code asks for these by name whether or not they are used.
pid_t gettid(void) { return (pid_t)syscall(SYS_gettid); }

#define NEWER(name, version, result, parameters, arguments)              \
  __asm__(".symver glibc_" #name ", " #name "@GLIBC_" version);           \
  extern result glibc_##name parameters;                                 \
  result name parameters { return glibc_##name arguments; }
NEWER(pkey_alloc, "2.27", int, (unsigned flags, unsigned rights), (flags, rights))
NEWER(pkey_free, "2.27", int, (int key), (key))
NEWER(pkey_get, "2.27", int, (int key), (key))
NEWER(pkey_set, "2.27", int, (int key, unsigned rights), (key, rights))
NEWER(pkey_mprotect, "2.27", int, (void *start, size_t length, int protection, int key), (start, length, protection, key))
#endif
