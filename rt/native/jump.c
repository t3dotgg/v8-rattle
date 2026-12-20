// For `set_jump` in cpu.rs.
#include <setjmp.h>

int rt_set_jump(sigjmp_buf target, int save, void (*first)(void *), void *data) {
    int way = sigsetjmp(target, save);
    if (!way) first(data);
    return way;
}
