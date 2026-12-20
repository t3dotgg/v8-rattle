// What libc has as variables, which Rattle can't import.
#include <stdio.h>

extern char **environ;

FILE *rt_stdin(void) { return stdin; }
FILE *rt_stdout(void) { return stdout; }
FILE *rt_stderr(void) { return stderr; }
char ***rt_environ(void) { return &environ; }
