// The program's own `operator new` and `operator delete`, which mark each block. run.sh links this into each program once more, and it has to print the same.
//
// `std::unique_ptr`, `std::string` and `std::vector` cross the border, so what one side has allocated the other one frees. If a library had such functions for
// itself, a block without the mark would come here, or one with a mark would go to `free`. Programs with jemalloc, tcmalloc or a sanitizer do the same. A sanitizer also
// wants a block to end as it was made: with `delete[]` if that was `new[]`, and with the same alignment and size.
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <new>

namespace {

constexpr uint64_t kAlive = 0x73e7a1c5b0092d4f, kDead = ~kAlive;
enum Kind : uint64_t { kOne, kArray };
struct Mark {
  uint64_t state;
  Kind kind;
  size_t size, align;  // `align` is 0 where nobody has named one
};

void* make(Kind kind, size_t size, size_t align = 0) {
  const size_t before = std::max(align, sizeof(Mark));
  char* block = static_cast<char*>(aligned_alloc(before, (size + 2 * before - 1) & ~(before - 1)));
  if (!block) return nullptr;
  reinterpret_cast<Mark*>(block + before)[-1] = {kAlive, kind, size, align};
  return block + before;
}

void* need(void* block) {
  if (!block) abort();
  return block;
}

constexpr size_t kUnknown = -1;
void end(Kind kind, void* p, size_t size = kUnknown, size_t align = 0) {
  if (!p) return;
  Mark& mark = static_cast<Mark*>(p)[-1];
  const char* wrong = mark.state == kDead                              ? "a block is freed twice"
                      : mark.state != kAlive                           ? "the program frees a block that its operator new has not made"
                      : mark.kind != kind                              ? "new and delete[], or new[] and delete"
                      : mark.align != align                            ? "a block is freed with another alignment"
                      : size != kUnknown && size != mark.size ? "a block is freed with another size"
                                                                       : nullptr;
  if (wrong) {
    fprintf(stderr, "%s\n", wrong);
    abort();
  }
  mark.state = kDead;
  free(static_cast<char*>(p) - std::max(align, sizeof(Mark)));
}

}  // namespace

using std::align_val_t, std::nothrow_t;
void* operator new(size_t n) { return need(make(kOne, n)); }
void* operator new[](size_t n) { return need(make(kArray, n)); }
void* operator new(size_t n, const nothrow_t&) noexcept { return make(kOne, n); }
void* operator new[](size_t n, const nothrow_t&) noexcept { return make(kArray, n); }
void* operator new(size_t n, align_val_t a) { return need(make(kOne, n, size_t(a))); }
void* operator new[](size_t n, align_val_t a) { return need(make(kArray, n, size_t(a))); }
void* operator new(size_t n, align_val_t a, const nothrow_t&) noexcept { return make(kOne, n, size_t(a)); }
void* operator new[](size_t n, align_val_t a, const nothrow_t&) noexcept { return make(kArray, n, size_t(a)); }
void operator delete(void* p) noexcept { end(kOne, p); }
void operator delete[](void* p) noexcept { end(kArray, p); }
void operator delete(void* p, size_t n) noexcept { end(kOne, p, n); }
void operator delete[](void* p, size_t n) noexcept { end(kArray, p, n); }
void operator delete(void* p, const nothrow_t&) noexcept { end(kOne, p); }
void operator delete[](void* p, const nothrow_t&) noexcept { end(kArray, p); }
void operator delete(void* p, align_val_t a) noexcept { end(kOne, p, kUnknown, size_t(a)); }
void operator delete[](void* p, align_val_t a) noexcept { end(kArray, p, kUnknown, size_t(a)); }
void operator delete(void* p, size_t n, align_val_t a) noexcept { end(kOne, p, n, size_t(a)); }
void operator delete[](void* p, size_t n, align_val_t a) noexcept { end(kArray, p, n, size_t(a)); }
void operator delete(void* p, align_val_t a, const nothrow_t&) noexcept { end(kOne, p, kUnknown, size_t(a)); }
void operator delete[](void* p, align_val_t a, const nothrow_t&) noexcept { end(kArray, p, kUnknown, size_t(a)); }
