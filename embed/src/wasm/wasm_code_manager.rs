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
    pub target: atomic<usize, __atomic_base<usize>>,
    pub signature: AtomicPtr<Ptr<MachineSignature>, __cxx_atomic_base_impl<Ptr<MachineSignature>>>,
}

impl NativeModule {
    pub unsafe fn try_load_source_map(&self, isolate: Ptr<Isolate>) {
        let load_wasm_source_map = isolate.wasm_load_source_map_callback();
        if load_wasm_source_map.is_none() {
            return;
        }
        if !self.get_wasm_source_map().is_null() {
            return;
        }
        let symbol = self.module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize);
        if !matches!(symbol.type_, WasmDebugSymbolsType::SourceMap) {
            return;
        }
        if symbol.external_url.is_empty() {
            return;
        }
        let wire_bytes = ModuleWireBytes::new(self.wire_bytes());
        let external_url = wire_bytes.get_name_or_null(symbol.external_url);
        rt::scoped!(
            string,
            external_url_string =
                string::with_value_and_n(external_url.data(), external_url.size(), rt::zeroed!(allocator<i8>))
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let source_map_str: Local<String> =
            rt::same_bytes(rt::known(load_wasm_source_map)(v8_isolate.raw(), external_url_string.c_str().raw()));
        if source_map_str.base.is_empty() {
            return;
        }
        self.set_wasm_source_map_if_unset(make_unique_wasm_module_source_map(v8_isolate, source_map_str));
    }
}

impl WasmCodeManager {
    pub unsafe fn construct(&self) {
        self.m().max_committed_code_space =
            V8_FLAGS.wasm_max_committed_code_mb.to_value().wrapping_mul(MB as u32) as usize;
        self.m().total_committed_code_space = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().critical_committed_code_space =
            atomic::<usize, __atomic_base<usize>>::from_value(self.max_committed_code_space / 2);
        self.native_modules_mutex.construct();
        self.lookup_map.construct();
        let object = get_platform_page_allocator();
        self.m().next_code_space_hint = atomic::<usize, __atomic_base<usize>>::from_value(
            Ptr::new(((*object.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(object.raw())).raw() as usize,
        );
        // Check that --wasm-max-code-space-size-mb is not set bigger than the default
        // value. Otherwise we run into DCHECKs or other crashes later.
        if !(DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB >= V8_FLAGS.wasm_max_code_space_size_mb.to_value()) {
            fatal_no_security_impact(
                c"kDefaultMaxWasmCodeSpaceSizeMb >= v8_flags.wasm_max_code_space_size_mb".p(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn commit(&self, region: AddressRegion) {
        // Reserve the size. Use CAS loop to avoid overflow on
        // {total_committed_code_space}.
        let mut old_value = self.total_committed_code_space.load(MEMORY_ORDER_SEQ_CST);
        loop {
            if region.size() > self.max_committed_code_space.wrapping_sub(old_value) {
                let oom_detail = FormattedString::<tuple_0>::new()
                    .shl_i8_2::<18>(Ptr::new(rt::literal(b"trying to commit \0")))
                    .shl::<_, TupleI8ArrayUsize_17, ()>(region.size())
                    .shl_i8::<21, TupleI8ArrayI8Usize_4, __integer_sequence_2>(Ptr::new(rt::literal(
                        b", already committed \0",
                    )))
                    .shl::<_, TupleI8ArrayUsizeFormattedStringPartI8Array_2, ()>(old_value);
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"Exceeding maximum wasm committed code space".p(),
                    Ptr::to(&mut OOMDetails {
                        is_heap_oom: false,
                        detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                    }),
                );
            }
            if self.total_committed_code_space.compare_exchange_weak(
                old_value.p(),
                old_value.wrapping_add(region.size()),
                MEMORY_ORDER_SEQ_CST,
            ) {
                break;
            }
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Setting rwx permissions for 0x%lx:0x%lx\n".p(), rt::va!(region.begin(), region.end()));
        }
        let object = get_page_allocator();
        let success: bool = ((*object.cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
            object.raw(),
            Ptr::new(region.begin() as *mut rt::c_void).raw(),
            region.size(),
            PageAllocatorPermission::ReadWriteExecute as u32,
        );
        if !success {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(region.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Commit wasm code space".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
    }

    pub unsafe fn decommit(&self, region: AddressRegion) {
        let allocator = get_page_allocator();
        self.total_committed_code_space.fetch_sub(region.size(), MEMORY_ORDER_SEQ_CST);
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"Decommitting system pages 0x%lx:0x%lx\n".p(), rt::va!(region.begin(), region.end()));
        }
        if !((*allocator.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
            allocator.raw(),
            Ptr::new(region.begin() as *mut rt::c_void).raw(),
            region.size(),
        ) {
            // Decommit can fail in near-OOM situations.
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(region.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Decommit Wasm code space".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
    }

    pub unsafe fn try_allocate(&self, ret: Ptr<VirtualMemory>, mut size: usize) {
        let page_allocator = get_page_allocator();
        let allocate_page_size: usize =
            ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(page_allocator.raw());
        size = round_up_usize(size, allocate_page_size as isize);
        let hint = self.next_code_space_hint.fetch_add(size, MEMORY_ORDER_RELAXED);
        // When we start exposing Wasm in jitless mode, then the jitless flag
        // will have to determine whether we set MapAsJittable or not.
        rt::object!(
            mem = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                size,
                PageAllocatorAllocationHint::new().with_address(Ptr::new(hint as *mut rt::c_void)),
                allocate_page_size,
                PageAllocatorPermission::NoAccessWillJitLater
            )
        );
        if !mem.is_reserved() {
            // Try resetting {next_code_space_hint}, which might fail if another thread
            // bumped it in the meantime.
            let mut bumped_hint = hint.wrapping_add(size);
            self.next_code_space_hint.compare_exchange_weak(bumped_hint.p(), hint, MEMORY_ORDER_RELAXED);
            ret.construct();
            return;
        }
        if FlagValues::TRACE_WASM_NATIVE_HEAP.to_value() {
            printf(c"VMem alloc: 0x%lx:0x%lx (%zu)\n".p(), rt::va!(mem.address(), mem.end(), mem.size()));
        }
        if mem.address() != hint {
            // If the hint was ignored, just store the end of the new vmem area
            // unconditionally, potentially racing with other concurrent allocations (it
            // does not really matter which end pointer we keep in that case).
            self.next_code_space_hint.store(mem.end(), MEMORY_ORDER_RELAXED);
        }
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        let success: bool = if Self::memory_protection_keys_enabled() {
            if ThreadIsolation::enabled() {
                ThreadIsolation::make_executable(mem.address(), mem.size())
            } else {
                MemoryProtectionKey::set_permissions_and_key(
                    *mem.region(),
                    PagePermissions::ReadWriteExecute,
                    RwxMemoryWriteScope::memory_protection_key(),
                )
            }
        } else {
            set_permissions(get_page_allocator(), mem.address(), mem.size(), PageAllocatorPermission::ReadWriteExecute)
        };
        if !success {
            let oom_detail = FormattedString::<tuple_0>::new()
                .shl_i8_2::<14>(Ptr::new(rt::literal(b"region size: \0")))
                .shl::<_, TupleI8ArrayUsize_16, ()>(mem.size());
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Make wasm code space executable".p(),
                Ptr::to(&mut OOMDetails {
                    is_heap_oom: false,
                    detail: Ptr::to(&mut oom_detail.print_to_array()).data_mut(),
                }),
            );
        }
        ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
            page_allocator.raw(),
            Ptr::new(mem.address() as *mut rt::c_void).raw(),
            mem.size(),
        );
        ThreadIsolation::register_jit_page(mem.address(), mem.size());
        ret.construct_move(mem);
    }
}
