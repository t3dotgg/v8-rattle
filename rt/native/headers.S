// Room for a longer list of segments. In all programs that list stands right behind the file's header, and the linker of the libraries leaves room for its own only. So Rattle's
// linker puts the whole list somewhere else. But `strip` writes it behind the header whatever stands there, and such a program doesn't start any more. A note comes first in a
// file, and the last step of a build gives its place to the list (tools/layout/unwind.rs).
.section .rattle.addresses, "a", @note
.p2align 2
.long 7, 2f - 1f, 1
.asciz "Rattle"
.p2align 2
1:
.zero 8 * 56 + 4
2:
