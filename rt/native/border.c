// For border.rs.
#include <link.h>

// The program or library that we are in: the linker puts its header first.
const void *rt_image(void) {
    extern const ElfW(Ehdr) __ehdr_start __attribute__((visibility("hidden")));
    return &__ehdr_start;
}
