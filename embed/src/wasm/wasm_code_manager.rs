// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-code-manager.cc, src/wasm/wasm-code-manager.h
// What libv8.so has in another form than src/wasm/wasm_code_manager.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiData {
    pub target: atomic<usize, AtomicBaseTrue<usize>>,
    pub signature: AtomicPtr<*const MachineSignature, __cxx_atomic_base_impl<*const MachineSignature>>,
}

impl FastApiData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            target: atomic::<usize, AtomicBaseTrue<usize>>::new(),
            signature: AtomicPtr::<*const MachineSignature, __cxx_atomic_base_impl<*const MachineSignature>>::new(),
        }
    }
}

impl NativeModule {
    /// Stores the signature of the C++ call target of an imported web API
    /// function. The signature got copied from the `FunctionTemplateInfo` object
    /// of the web API function into the `signature_storage` of the `WasmModule` so
    /// that it stays alive as long as the `WasmModule` exists.
    #[inline]
    pub unsafe fn set_fast_api_signature(this: *mut Self, func_index: i32, sig: *const MachineSignature) {
        AtomicPtr::<*const MachineSignature, __cxx_atomic_base_impl<*const MachineSignature>>::assign(
            &raw mut (*(*this).fast_api_data.index(func_index as isize)).signature,
            sig,
        );
    }
}

impl NativeModule {
    pub unsafe fn try_load_source_map(this: *mut Self, isolate: *mut Isolate) {
        let load_wasm_source_map = Isolate::wasm_load_source_map_callback(isolate);
        if load_wasm_source_map.is_none() {
            return;
        }
        if !Self::get_wasm_source_map(this).is_null() {
            return;
        }
        let symbol = array::<WasmDebugSymbols, 3>::index(
            &raw const (*(*this).module.arrow()).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize,
        );
        if !matches!((*symbol).type_, WasmDebugSymbolsType::SourceMap) {
            return;
        }
        if (*symbol).external_url.is_empty() {
            return;
        }
        let wire_bytes = ModuleWireBytes::new(Self::wire_bytes(this));
        let external_url = ModuleWireBytes::get_name_or_null(&raw const wire_bytes, (*symbol).external_url);
        rt::scoped!(
            string,
            external_url_string =
                string::with_s_and_n(external_url.data(), external_url.size(), rt::zeroed!(allocator<i8>))
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        let source_map_str: Local<String> =
            rt::same_bytes(rt::known(load_wasm_source_map)(v8_isolate, string::c_str(&raw const external_url_string)));
        if source_map_str.base.base.is_empty() {
            return;
        }
        Self::set_wasm_source_map_if_unset(this, make_unique_wasm_module_source_map(v8_isolate, source_map_str));
    }
}

impl WasmCodeManager {
    pub unsafe fn construct(this: *mut Self) {
        (*this).max_committed_code_space =
            V8_FLAGS.wasm_max_committed_code_mb.to_u32().wrapping_mul(MB as u32) as usize;
        (*this).total_committed_code_space = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).critical_committed_code_space =
            atomic::<usize, AtomicBaseTrue<usize>>::from_d((*this).max_committed_code_space / 2);
        Mutex::construct(&raw mut (*this).native_modules_mutex);
        MapUsizePairUsize::construct(&raw mut (*this).lookup_map);
        let object = get_platform_page_allocator();
        (*this).next_code_space_hint =
            atomic::<usize, AtomicBaseTrue<usize>>::from_d(
                ((**(object as *const *const PageAllocatorVtable)).get_random_mmap_addr)(object) as usize
            );
        // Check that --wasm-max-code-space-size-mb is not set bigger than the default
        // value. Otherwise we run into DCHECKs or other crashes later.
        if !(DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB >= V8_FLAGS.wasm_max_code_space_size_mb.to_u32()) {
            fatal_no_security_impact(
                c"kDefaultMaxWasmCodeSpaceSizeMb >= v8_flags.wasm_max_code_space_size_mb".as_ptr(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn commit(this: *mut Self, region: AddressRegion) {
        // Reserve the size. Use CAS loop to avoid overflow on
        // {total_committed_code_space}.
        let mut old_value = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).total_committed_code_space.base.base,
            MEMORY_ORDER_SEQ_CST,
        );
        loop {
            if region.size() > (*this).max_committed_code_space.wrapping_sub(old_value) {
                let oom_detail = FormattedString::<TupleI8ArrayI8Usize_4>::shl::<usize>(
                    &FormattedString::<TupleI8ArrayUsize_22>::shl::<21>(
                        &FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 18]>>>::shl::<usize>(
                            &FormattedString::<tuple_0>::shl_i8::<18>(
                                &FormattedString::<tuple_0>::new(),
                                rt::literal(b"trying to commit \0"),
                            ),
                            region.size(),
                        ),
                        rt::literal(b", already committed \0"),
                    ),
                    old_value,
                );
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"Exceeding maximum wasm committed code space".as_ptr(),
                    &OOMDetails {
                        is_heap_oom: false,
                        detail: array::<i8, 78>::data_mut(&mut FormattedString::<
                            TupleI8ArrayUsizeFormattedStringPartI8Array_2,
                        >::print_to_array(
                            &raw const oom_detail
                        )),
                    },
                );
            }
            if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).total_committed_code_space.base.base,
                &raw mut old_value,
                old_value.wrapping_add(region.size()),
                MEMORY_ORDER_SEQ_CST,
            ) {
                break;
            }
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Setting rwx permissions for 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        let object = get_page_allocator();
        let success: bool = ((**(object as *const *const PageAllocatorVtable)).recommit_pages)(
            object,
            region.begin() as *mut rt::c_void,
            region.size(),
            PageAllocatorPermission::ReadWriteExecute as u32,
        );
        if !success {
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                region.size(),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Commit wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
    }

    pub unsafe fn decommit(this: *mut Self, region: AddressRegion) {
        let allocator = get_page_allocator();
        AtomicBaseTrue::<usize>::fetch_sub(
            &raw mut (*this).total_committed_code_space.base,
            region.size(),
            MEMORY_ORDER_SEQ_CST,
        );
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(c"Decommitting system pages 0x%lx:0x%lx\n".as_ptr(), rt::va!(region.begin(), region.end()));
        }
        if !((**(allocator as *const *const PageAllocatorVtable)).decommit_pages)(
            allocator,
            region.begin() as *mut rt::c_void,
            region.size(),
        ) {
            // Decommit can fail in near-OOM situations.
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                region.size(),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit Wasm code space".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
    }

    pub unsafe fn try_allocate(ret: *mut VirtualMemory, this: *mut Self, mut size: usize) {
        let page_allocator = get_page_allocator();
        let allocate_page_size: usize =
            ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator);
        size = round_up_usize(size, allocate_page_size as isize);
        let hint =
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).next_code_space_hint.base, size, MEMORY_ORDER_RELAXED);
        // When we start exposing Wasm in jitless mode, then the jitless flag
        // will have to determine whether we set MapAsJittable or not.
        rt::object!(
            mem = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                size,
                PageAllocatorAllocationHint::new().with_address(hint as *mut rt::c_void),
                allocate_page_size,
                PageAllocatorPermission::NoAccessWillJitLater
            )
        );
        if !VirtualMemory::is_reserved(mem) {
            // Try resetting {next_code_space_hint}, which might fail if another thread
            // bumped it in the meantime.
            let mut bumped_hint = hint.wrapping_add(size);
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).next_code_space_hint.base.base,
                &raw mut bumped_hint,
                hint,
                MEMORY_ORDER_RELAXED,
            );
            VirtualMemory::construct(ret);
            return;
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_bool() {
            print_f(
                c"VMem alloc: 0x%lx:0x%lx (%zu)\n".as_ptr(),
                rt::va!(VirtualMemory::address(mem), VirtualMemory::end(mem), VirtualMemory::size(mem)),
            );
        }
        if VirtualMemory::address(mem) != hint {
            // If the hint was ignored, just store the end of the new vmem area
            // unconditionally, potentially racing with other concurrent allocations (it
            // does not really matter which end pointer we keep in that case).
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                &raw mut (*this).next_code_space_hint.base.base,
                VirtualMemory::end(mem),
                MEMORY_ORDER_RELAXED,
            );
        }
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        let success: bool = if Self::memory_protection_keys_enabled() {
            if ThreadIsolation::enabled() {
                ThreadIsolation::make_executable(VirtualMemory::address(mem), VirtualMemory::size(mem))
            } else {
                MemoryProtectionKey::set_permissions_and_key(
                    *VirtualMemory::region(mem),
                    PagePermissions::ReadWriteExecute,
                    RwxMemoryWriteScope::memory_protection_key(),
                )
            }
        } else {
            set_permissions(
                get_page_allocator(),
                VirtualMemory::address(mem),
                VirtualMemory::size(mem),
                PageAllocatorPermission::ReadWriteExecute,
            )
        };
        if !success {
            let oom_detail = FormattedString::<TupleI8ArrayI8<FormattedStringPartI8<[i8; 14]>>>::shl::<usize>(
                &FormattedString::<tuple_0>::shl_i8::<14>(
                    &FormattedString::<tuple_0>::new(),
                    rt::literal(b"region size: \0"),
                ),
                VirtualMemory::size(mem),
            );
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Make wasm code space executable".as_ptr(),
                &OOMDetails {
                    is_heap_oom: false,
                    detail: array::<i8, 34>::data_mut(&mut FormattedString::<TupleI8ArrayUsize_21>::print_to_array(
                        &raw const oom_detail,
                    )),
                },
            );
        }
        ((**(page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
            page_allocator,
            VirtualMemory::address(mem) as *mut rt::c_void,
            VirtualMemory::size(mem),
        );
        ThreadIsolation::register_jit_page(VirtualMemory::address(mem), VirtualMemory::size(mem));
        VirtualMemory::construct_move(ret, mem);
    }
}

impl NativeModule {
    /// Get or create the debug info for this NativeModule.
    pub unsafe fn get_debug_info(this: *mut Self) -> *mut DebugInfo {
        let _guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).allocation_mutex));
        if !(*this).debug_info.to_bool() {
            unique_ptr::<DebugInfo, default_delete<DebugInfo>>::assign_move_unique_ptr(
                &raw mut (*this).debug_info,
                &mut rt::scoped(
                    make_unique_4::<*mut Self, unique_ptr<DebugInfo, default_delete<DebugInfo>>, DebugInfo>(this),
                )
                .0,
            );
        }
        (*this).debug_info.get()
    }
}
