// For zap.rs: the bytes that memory gets before its first value and after its last.
#include <stdlib.h>

const unsigned char *rt_zap(void) {
    static unsigned char bytes[2];
    const char *text = getenv("V8R_ZAP");
    const unsigned long both = text ? strtoul(text, NULL, 16) : 0xaadd;
    bytes[0] = both >> 8, bytes[1] = both & 255;
    return bytes;
}
