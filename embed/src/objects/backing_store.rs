// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/backing-store.cc, src/objects/backing-store.h
// What libv8.so has in another form than src/objects/backing_store.rs, or alone.

use super::*;
use crate::imports::address_of__ZN2v812BackingStore12EmptyDeleterEPvmS1_;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;

/// Custom deleter for the backing stores that wrap memory blocks that are
/// allocated with a custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleterInfo {
    pub callback: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
    pub data: Ptr<rt::c_void>,
}

impl BackingStore {
    pub unsafe fn destroy(&self) {
        'body: {
            GlobalBackingStoreRegistry::unregister(self.p());
            let _clear_shared_allocator = rt::scoped(ClearSharedAllocator { bs: self.p() });
            if self.buffer_start.is_null() {
                break 'body;
            }
            let free_resizable_memory = move || {
                let region = get_reserved_region(
                    self.has_guard_regions(),
                    self.wasm_memory_flag(),
                    self.buffer_start,
                    self.byte_capacity,
                );
                if !region.is_empty() && !self.page_allocator.expired() {
                    rt::scoped!(shared_ptr<PageAllocator>, page_allocator = self.page_allocator.lock());
                    free_pages(page_allocator.get(), Ptr::new(region.begin() as *mut rt::c_void), region.size());
                }
            };
            if self.is_wasm_memory() {
                let reservation_size = Self::get_wasm_reservation_size(
                    self.has_guard_regions(),
                    self.byte_capacity,
                    self.wasm_memory_flag(),
                );
                if FlagValues::TRACE_BACKING_STORE.to_value() {
                    printf(
                        c"BSw:free  bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".p(),
                        rt::va!(
                            self.p(),
                            self.buffer_start,
                            self.byte_length(MEMORY_ORDER_RELAXED),
                            self.byte_capacity,
                            reservation_size
                        ),
                    );
                }
                if *self.has_guard_regions().to_ref() {
                    unregister_covered_memory(self.buffer_start.raw() as usize, reservation_size);
                }
                if *self.is_shared().to_ref() {
                    // Deallocate the list of attached memory objects.
                    let shared_data = self.get_shared_wasm_memory_data();
                    if !shared_data.is_null() {
                        shared_data.destroy();
                        rt::operator_delete(shared_data.cast::<rt::c_void>());
                    }
                }
                // Wasm memories are always allocated through the page allocator.
                free_resizable_memory();
                break 'body;
            }
            if *self.is_resizable_by_js().to_ref() {
                free_resizable_memory();
                break 'body;
            }
            if self.custom_deleter() {
                if FlagValues::TRACE_BACKING_STORE.to_value() {
                    printf(
                        c"BS:custom deleter bs=%p mem=%p (length=%zu, capacity=%zu)\n".p(),
                        rt::va!(
                            self.p(),
                            self.buffer_start,
                            self.byte_length(MEMORY_ORDER_RELAXED),
                            self.byte_capacity
                        ),
                    );
                }
                rt::known(self.type_specific_data.deleter().callback)(
                    self.buffer_start.raw(),
                    self.byte_length.to_value(),
                    self.type_specific_data.deleter().data.raw(),
                );
                break 'body;
            }
            // JSArrayBuffer backing store. Deallocate through the embedder's allocator.
            let allocator = self.get_v8_api_array_buffer_allocator();
            if FlagValues::TRACE_BACKING_STORE.to_value() {
                printf(
                    c"BS:free   bs=%p mem=%p (length=%zu, capacity=%zu)\n".p(),
                    rt::va!(self.p(), self.buffer_start, self.byte_length(MEMORY_ORDER_RELAXED), self.byte_capacity),
                );
            }
            ((*allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).free)(
                allocator.raw(),
                self.buffer_start.raw(),
                self.byte_length.to_value(),
            );
        }
        self.type_specific_data.destroy();
        self.page_allocator.destroy();
    }
}

impl BackingStore {
    /// Allocate an array buffer backing store using the default method,
    /// which currently is the embedder-provided array buffer allocator.
    /// Allocate a backing store using the array buffer allocator from the embedder.
    pub unsafe fn allocate(
        isolate: Ptr<Isolate>,
        byte_length: usize,
        shared: SharedFlag,
        initialized: InitializedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut buffer_start: Ptr<rt::c_void> = Ptr::null();
        let allocator = isolate.array_buffer_allocator();
        check_not_null!(allocator, c"(allocator) != nullptr");
        if byte_length > ((*allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(allocator.raw()) {
            return unique_ptr::new();
        }
        if byte_length != 0 {
            let counters = isolate.counters();
            let mb_length = (byte_length / MB as usize) as i32;
            if mb_length > 0 {
                counters.array_buffer_big_allocations().add_sample(mb_length);
            }
            let allocate_buffer = move |byte_length: usize| -> Ptr<rt::c_void> {
                if !*initialized.to_ref() {
                    return Ptr::new(((*allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate_uninitialized)(
                        allocator.raw(),
                        byte_length,
                    ));
                }
                Ptr::new(((*allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate)(
                    allocator.raw(),
                    byte_length,
                ))
            };
            buffer_start = isolate.heap_mut().allocate_external_backing_store(
                Ptr::to(&mut rt::scoped::<function_2<usize, *mut rt::c_void>>(rt::function!(allocate_buffer(_))).0),
                byte_length,
            );
            if buffer_start.is_null() {
                // Allocation failed.
                counters.array_buffer_new_size_failures().add_sample(mb_length);
                return unique_ptr::new();
            }
            // Check to catch use of a non-sandbox-compatible ArrayBufferAllocator.
            check_with_msg!(isolate.isolate_group().sandbox().contains_void(buffer_start), c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.");
        }
        let result = rt::operator_new(size_of::<Self>()).cast::<Self>();
        result.construct(
            /* start */ buffer_start,
            /* length */ byte_length,
            /* max length */ byte_length,
            /* capacity */ byte_length,
            shared,
            ResizableFlag::new(false),
            ImmutableFlag::new(false),
            WasmMemoryFlag::NotWasm,
            HasGuardRegions::new(false),
            CustomDeleter::new(false),
            EmptyDeleter::new(false),
        );
        result.set_page_allocator(isolate.isolate_group().get_backing_store_page_allocator());
        if FlagValues::TRACE_BACKING_STORE.to_value() {
            printf(c"BS:alloc  bs=%p mem=%p (length=%zu)\n".p(), rt::va!(result, result.buffer_start(), byte_length));
        }
        result.set_allocator_from_isolate(isolate);
        unique_ptr::with_ptr(result)
    }
}

impl BackingStore {
    /// Create a backing store that wraps existing allocated memory.
    pub unsafe fn wrap_allocation(
        allocation_base: Ptr<rt::c_void>,
        allocation_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
        shared: SharedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let is_empty_deleter =
            rt::fn_address(deleter)
                == rt::fn_address(rt::fn_from_word::<
                    Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
                >(address_of__ZN2v812BackingStore12EmptyDeleterEPvmS1_() as usize));
        let result = rt::operator_new(size_of::<Self>()).cast::<Self>();
        result.construct(
            /* start */ allocation_base,
            /* length */ allocation_length,
            /* max length */ allocation_length,
            /* capacity */ allocation_length,
            shared,
            ResizableFlag::new(false),
            ImmutableFlag::new(false),
            WasmMemoryFlag::NotWasm,
            HasGuardRegions::new(false),
            CustomDeleter::new(true),
            EmptyDeleter::from_copy(is_empty_deleter),
        );
        *result.type_specific_data.deleter().m() = DeleterInfo { callback: deleter, data: deleter_data };
        if FlagValues::TRACE_BACKING_STORE.to_value() {
            printf(
                c"BS:wrap   bs=%p mem=%p (length=%zu)\n".p(),
                rt::va!(result, result.buffer_start(), result.byte_length(MEMORY_ORDER_RELAXED)),
            );
        }
        unique_ptr::with_ptr(result)
    }
}
