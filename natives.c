// Written by cpp2rt: addresses of what a library defines, and assembly.
// test/unittests/base/platform/platform-unittest.cc:47
_Alignas(16384) char v8r_ecb62229be5677b2[16384] = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";
// test/unittests/base/platform/platform-unittest.cc:382
_Alignas(16384) char v8r_ea89a7687e07fea5[16384] = "";
// test/unittests/heap/cppgc/stack-unittest.cc:333
void asm_mov_05cd3ef5(void) {
  __asm__("mov $0, %%r15" : : : "r15");
}
// test/unittests/heap/cppgc/stack-unittest.cc:333
void asm_mov_12975e80(void) {
  __asm__("mov $0, %%r14" : : : "r14");
}
// test/unittests/heap/cppgc/stack-unittest.cc:333
void asm_mov_2d9b15e6(void) {
  __asm__("mov $0, %%r12" : : : "r12");
}
// test/unittests/heap/cppgc/stack-unittest.cc:333
void asm_mov_5f955880(void) {
  __asm__("mov $0, %%rbx" : : : "rbx");
}
// test/unittests/heap/cppgc/stack-unittest.cc:333
void asm_mov_d9bd898f(void) {
  __asm__("mov $0, %%r13" : : : "r13");
}
// test/unittests/heap/cppgc/stack-unittest.cc:377
__attribute__((force_align_arg_pointer, no_sanitize("address"))) void asm_mov_mov_mov_09ad0832(void* p0, void* p1, void* p2, void* p3) {
  char aligned[16] __attribute__((aligned(16)));
  __asm__ volatile("mov %0, %%r14\n mov %1, %%rdi\n mov %2, %%rsi\n call *%3\n mov $0, %%r14" : : "r"(p0), "r"(p1), "r"(p2), "rm"(p3), "m"(aligned) : "memory", "r14", "rdi", "rsi", "cc");
}
// test/unittests/heap/cppgc/stack-unittest.cc:377
__attribute__((force_align_arg_pointer, no_sanitize("address"))) void asm_mov_mov_mov_35af0126(void* p0, void* p1, void* p2, void* p3) {
  char aligned[16] __attribute__((aligned(16)));
  __asm__ volatile("mov %0, %%r12\n mov %1, %%rdi\n mov %2, %%rsi\n call *%3\n mov $0, %%r12" : : "r"(p0), "r"(p1), "r"(p2), "rm"(p3), "m"(aligned) : "memory", "r12", "rdi", "rsi", "cc");
}
// test/unittests/heap/cppgc/stack-unittest.cc:377
__attribute__((force_align_arg_pointer, no_sanitize("address"))) void asm_mov_mov_mov_4f470f1a(void* p0, void* p1, void* p2, void* p3) {
  char aligned[16] __attribute__((aligned(16)));
  __asm__ volatile("mov %0, %%rbx\n mov %1, %%rdi\n mov %2, %%rsi\n call *%3\n mov $0, %%rbx" : : "r"(p0), "r"(p1), "r"(p2), "rm"(p3), "m"(aligned) : "memory", "rbx", "rdi", "rsi", "cc");
}
// test/unittests/heap/cppgc/stack-unittest.cc:377
__attribute__((force_align_arg_pointer, no_sanitize("address"))) void asm_mov_mov_mov_70ffdb17(void* p0, void* p1, void* p2, void* p3) {
  char aligned[16] __attribute__((aligned(16)));
  __asm__ volatile("mov %0, %%r15\n mov %1, %%rdi\n mov %2, %%rsi\n call *%3\n mov $0, %%r15" : : "r"(p0), "r"(p1), "r"(p2), "rm"(p3), "m"(aligned) : "memory", "r15", "rdi", "rsi", "cc");
}
// test/unittests/heap/cppgc/stack-unittest.cc:377
__attribute__((force_align_arg_pointer, no_sanitize("address"))) void asm_mov_mov_mov_ea938657(void* p0, void* p1, void* p2, void* p3) {
  char aligned[16] __attribute__((aligned(16)));
  __asm__ volatile("mov %0, %%r13\n mov %1, %%rdi\n mov %2, %%rsi\n call *%3\n mov $0, %%r13" : : "r"(p0), "r"(p1), "r"(p2), "rm"(p3), "m"(aligned) : "memory", "r13", "rdi", "rsi", "cc");
}
extern char _ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E[];
void* address_of__ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E(void) { return _ZN15partition_alloc8internal21PartitionAddressSpace18zero_segment_size_E; }
extern char _ZN4absl12log_internal9kCharNullE[];
void* address_of__ZN4absl12log_internal9kCharNullE(void) { return _ZN4absl12log_internal9kCharNullE; }
extern char _ZN4absl14ascii_internal13kPropertyBitsE[];
void* address_of__ZN4absl14ascii_internal13kPropertyBitsE(void) { return _ZN4absl14ascii_internal13kPropertyBitsE; }
extern char _ZN4absl15random_internal26gaussian_distribution_base3zg_E[];
void* address_of__ZN4absl15random_internal26gaussian_distribution_base3zg_E(void) { return _ZN4absl15random_internal26gaussian_distribution_base3zg_E; }
extern char _ZN4absl16raw_log_internal21internal_log_functionE[];
void* address_of__ZN4absl16raw_log_internal21internal_log_functionE(void) { return _ZN4absl16raw_log_internal21internal_log_functionE; }
extern char _ZNSt4__Cr3cinE[];
void* address_of__ZNSt4__Cr3cinE(void) { return _ZNSt4__Cr3cinE; }
extern char _ZNSt4__Cr4cerrE[];
void* address_of__ZNSt4__Cr4cerrE(void) { return _ZNSt4__Cr4cerrE; }
extern char _ZNSt4__Cr4clogE[];
void* address_of__ZNSt4__Cr4clogE(void) { return _ZNSt4__Cr4clogE; }
extern char _ZNSt4__Cr4coutE[];
void* address_of__ZNSt4__Cr4coutE(void) { return _ZNSt4__Cr4coutE; }
extern char _ZNSt4__Cr5ctypeIcE2idE[];
void* address_of__ZNSt4__Cr5ctypeIcE2idE(void) { return _ZNSt4__Cr5ctypeIcE2idE; }
extern char _ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE[];
void* address_of__ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE(void) { return _ZNSt4__Cr7codecvtIcc11__mbstate_tE2idE; }
extern char _ZNSt4__Cr7collateIcE2idE[];
void* address_of__ZNSt4__Cr7collateIcE2idE(void) { return _ZNSt4__Cr7collateIcE2idE; }
extern char _ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE[];
void* address_of__ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE(void) { return _ZNSt4__Cr7num_getIcNS_19istreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE; }
extern char _ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE[];
void* address_of__ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE(void) { return _ZNSt4__Cr7num_putIcNS_19ostreambuf_iteratorIcNS_11char_traitsIcEEEEE2idE; }
extern char _ZNSt4__Cr8numpunctIcE2idE[];
void* address_of__ZNSt4__Cr8numpunctIcE2idE(void) { return _ZNSt4__Cr8numpunctIcE2idE; }
extern char _ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE[];
void* address_of__ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE(void) { return _ZTTNSt4__Cr13basic_ostreamIcNS_11char_traitsIcEEEE; }
extern char _ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE[];
void* address_of__ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE(void) { return _ZTTNSt4__Cr14basic_ifstreamIcNS_11char_traitsIcEEEE; }
extern char _ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE[];
void* address_of__ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE(void) { return _ZTTNSt4__Cr14basic_ofstreamIcNS_11char_traitsIcEEEE; }
extern char _ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE[];
void* address_of__ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE(void) { return _ZTTNSt4__Cr18basic_stringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE; }
extern char _ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE[];
void* address_of__ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE(void) { return _ZTTNSt4__Cr19basic_istringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE; }
extern char _ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE[];
void* address_of__ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE(void) { return _ZTTNSt4__Cr19basic_ostringstreamIcNS_11char_traitsIcEENS_9allocatorIcEEEE; }
extern char _ZTVN4absl14flags_internal8FlagImplE[];
void* address_of__ZTVN4absl14flags_internal8FlagImplE(void) { return _ZTVN4absl14flags_internal8FlagImplE; }
extern char _ZTVN4absl15CommandLineFlagE[];
void* address_of__ZTVN4absl15CommandLineFlagE(void) { return _ZTVN4absl15CommandLineFlagE; }
extern char _ZTVN6icu_7811ReplaceableE[];
void* address_of__ZTVN6icu_7811ReplaceableE(void) { return _ZTVN6icu_7811ReplaceableE; }
extern char _ZTVN6icu_7813FieldPositionE[];
void* address_of__ZTVN6icu_7813FieldPositionE(void) { return _ZTVN6icu_7813FieldPositionE; }
extern char _ZTVN6icu_7813UnicodeStringE[];
void* address_of__ZTVN6icu_7813UnicodeStringE(void) { return _ZTVN6icu_7813UnicodeStringE; }
extern char _ZTVN6icu_7814FormattedValueE[];
void* address_of__ZTVN6icu_7814FormattedValueE(void) { return _ZTVN6icu_7814FormattedValueE; }
extern char _ZTVN6icu_786Locale8IteratorE[];
void* address_of__ZTVN6icu_786Locale8IteratorE(void) { return _ZTVN6icu_786Locale8IteratorE; }
extern char _ZTVN6icu_786number15FormattedNumberE[];
void* address_of__ZTVN6icu_786number15FormattedNumberE(void) { return _ZTVN6icu_786number15FormattedNumberE; }
extern char _ZTVN6icu_786number20FormattedNumberRangeE[];
void* address_of__ZTVN6icu_786number20FormattedNumberRangeE(void) { return _ZTVN6icu_786number20FormattedNumberRangeE; }
extern char _ZTVN6icu_787UObjectE[];
void* address_of__ZTVN6icu_787UObjectE(void) { return _ZTVN6icu_787UObjectE; }
extern char _ZTVN6icu_788ByteSinkE[];
void* address_of__ZTVN6icu_788ByteSinkE(void) { return _ZTVN6icu_788ByteSinkE; }
extern char _ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE[];
void* address_of__ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE(void) { return _ZTVNSt4__Cr13basic_filebufIcNS_11char_traitsIcEEEE; }
extern char _ZTVNSt4__Cr14__shared_countE[];
void* address_of__ZTVNSt4__Cr14__shared_countE(void) { return _ZTVNSt4__Cr14__shared_countE; }
extern char _ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE[];
void* address_of__ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE(void) { return _ZTVNSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE; }
extern char _ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE[];
void* address_of__ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE(void) { return _ZTVNSt4__Cr15basic_stringbufIcNS_11char_traitsIcEENS_9allocatorIcEEEE; }
extern char _ZTVNSt4__Cr17__assoc_sub_stateE[];
void* address_of__ZTVNSt4__Cr17__assoc_sub_stateE(void) { return _ZTVNSt4__Cr17__assoc_sub_stateE; }
extern char _ZTVNSt4__Cr17bad_function_callE[];
void* address_of__ZTVNSt4__Cr17bad_function_callE(void) { return _ZTVNSt4__Cr17bad_function_callE; }
extern char _ZTVNSt4__Cr19__shared_weak_countE[];
void* address_of__ZTVNSt4__Cr19__shared_weak_countE(void) { return _ZTVNSt4__Cr19__shared_weak_countE; }
extern char _ZTVNSt4__Cr8ios_baseE[];
void* address_of__ZTVNSt4__Cr8ios_baseE(void) { return _ZTVNSt4__Cr8ios_baseE; }
extern char _ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE[];
void* address_of__ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE(void) { return _ZTVNSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE; }
extern char _ZTVSt12length_error[];
void* address_of__ZTVSt12length_error(void) { return _ZTVSt12length_error; }
extern char _ZTVSt12out_of_range[];
void* address_of__ZTVSt12out_of_range(void) { return _ZTVSt12out_of_range; }
extern char _ZTVSt16invalid_argument[];
void* address_of__ZTVSt16invalid_argument(void) { return _ZTVSt16invalid_argument; }
extern char _ZTVSt19bad_optional_access[];
void* address_of__ZTVSt19bad_optional_access(void) { return _ZTVSt19bad_optional_access; }
extern char _ZTVSt9exception[];
void* address_of__ZTVSt9exception(void) { return _ZTVSt9exception; }
extern char __libc_stack_end[];
void* address_of___libc_stack_end(void) { return __libc_stack_end; }
extern char environ[];
void* address_of_environ(void) { return environ; }
__asm__(".text\n.weak pkey_alloc\n.globl address_of_pkey_alloc, weak_pkey_alloc\n.hidden address_of_pkey_alloc, weak_pkey_alloc\naddress_of_pkey_alloc: movq pkey_alloc@GOTPCREL(%rip), %rax\nret\nweak_pkey_alloc: jmp *pkey_alloc@GOTPCREL(%rip)\n");
__asm__(".text\n.weak pkey_free\n.globl address_of_pkey_free, weak_pkey_free\n.hidden address_of_pkey_free, weak_pkey_free\naddress_of_pkey_free: movq pkey_free@GOTPCREL(%rip), %rax\nret\nweak_pkey_free: jmp *pkey_free@GOTPCREL(%rip)\n");
__asm__(".text\n.weak pkey_get\n.globl address_of_pkey_get, weak_pkey_get\n.hidden address_of_pkey_get, weak_pkey_get\naddress_of_pkey_get: movq pkey_get@GOTPCREL(%rip), %rax\nret\nweak_pkey_get: jmp *pkey_get@GOTPCREL(%rip)\n");
__asm__(".text\n.weak pkey_mprotect\n.globl address_of_pkey_mprotect, weak_pkey_mprotect\n.hidden address_of_pkey_mprotect, weak_pkey_mprotect\naddress_of_pkey_mprotect: movq pkey_mprotect@GOTPCREL(%rip), %rax\nret\nweak_pkey_mprotect: jmp *pkey_mprotect@GOTPCREL(%rip)\n");
__asm__(".text\n.weak pkey_set\n.globl address_of_pkey_set, weak_pkey_set\n.hidden address_of_pkey_set, weak_pkey_set\naddress_of_pkey_set: movq pkey_set@GOTPCREL(%rip), %rax\nret\nweak_pkey_set: jmp *pkey_set@GOTPCREL(%rip)\n");
extern char stderr[];
void* address_of_stderr(void) { return stderr; }
extern char stdin[];
void* address_of_stdin(void) { return stdin; }
extern char stdout[];
void* address_of_stdout(void) { return stdout; }
extern char v8_Default_embedded_blob_code_[];
void* address_of_v8_Default_embedded_blob_code_(void) { return v8_Default_embedded_blob_code_; }
extern char v8_Default_embedded_blob_code_size_[];
void* address_of_v8_Default_embedded_blob_code_size_(void) { return v8_Default_embedded_blob_code_size_; }
extern char v8_Default_embedded_blob_data_[];
void* address_of_v8_Default_embedded_blob_data_(void) { return v8_Default_embedded_blob_data_; }
extern char v8_Default_embedded_blob_data_size_[];
void* address_of_v8_Default_embedded_blob_data_size_(void) { return v8_Default_embedded_blob_data_size_; }
extern char v8r_ea89a7687e07fea5[];
void* address_of_v8r_ea89a7687e07fea5(void) { return v8r_ea89a7687e07fea5; }
extern char v8r_ecb62229be5677b2[];
void* address_of_v8r_ecb62229be5677b2(void) { return v8r_ecb62229be5677b2; }
#ifdef RT_LIBRARY
// Hidden, since a program can load several such libraries.
__attribute__((visibility("hidden"))) unsigned long rt_first_call(void);
__attribute__((visibility("hidden"))) void rt_library_begins(unsigned long), rt_start_library(void);
__attribute__((constructor)) static void start_library(void) {
    rt_library_begins(rt_first_call());
    rt_start_library();
}
#endif
