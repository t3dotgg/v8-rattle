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
    pub data: *mut rt::c_void,
}

impl BackingStore {
    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            GlobalBackingStoreRegistry::unregister(this);
            let _clear_shared_allocator = rt::scoped(ClearSharedAllocator { bs: this });
            if (*this).buffer_start.is_null() {
                break 'body;
            }
            let free_resizable_memory = move || {
                let region = get_reserved_region(
                    Self::has_guard_regions(this),
                    Self::wasm_memory_flag(this),
                    (*this).buffer_start,
                    (*this).byte_capacity,
                );
                if !region.is_empty() && !(*this).page_allocator.expired() {
                    rt::scoped!(
                        shared_ptr<PageAllocator>,
                        page_allocator = weak_ptr::<PageAllocator>::lock(&raw const (*this).page_allocator)
                    );
                    free_pages(page_allocator.get(), region.begin() as *mut rt::c_void, region.size());
                }
            };
            if Self::is_wasm_memory(this) {
                let reservation_size = Self::get_wasm_reservation_size(
                    Self::has_guard_regions(this),
                    (*this).byte_capacity,
                    Self::wasm_memory_flag(this),
                );
                if FlagValues::TRACE_BACKING_STORE.to_bool() {
                    print_f(
                        c"BSw:free  bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".as_ptr(),
                        rt::va!(
                            this,
                            (*this).buffer_start,
                            Self::byte_length(this, MEMORY_ORDER_RELAXED),
                            (*this).byte_capacity,
                            reservation_size
                        ),
                    );
                }
                if *HasGuardRegions::to_bool(&Self::has_guard_regions(this)) {
                    unregister_covered_memory((*this).buffer_start as usize, reservation_size);
                }
                if *SharedFlag::to_bool(&Self::is_shared(this)) {
                    // Deallocate the list of attached memory objects.
                    let shared_data = Self::get_shared_wasm_memory_data(this);
                    if !shared_data.is_null() {
                        SharedWasmMemoryData::destroy(shared_data);
                        rt::operator_delete(shared_data as *mut rt::c_void);
                    }
                }
                // Wasm memories are always allocated through the page allocator.
                free_resizable_memory();
                break 'body;
            }
            if *ResizableFlag::to_bool(&Self::is_resizable_by_js(this)) {
                free_resizable_memory();
                break 'body;
            }
            if Self::custom_deleter(this) {
                if FlagValues::TRACE_BACKING_STORE.to_bool() {
                    print_f(
                        c"BS:custom deleter bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                        rt::va!(
                            this,
                            (*this).buffer_start,
                            Self::byte_length(this, MEMORY_ORDER_RELAXED),
                            (*this).byte_capacity
                        ),
                    );
                }
                rt::known((*(*this).type_specific_data.deleter()).callback)(
                    (*this).buffer_start,
                    __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                        &raw const (*this).byte_length.base.base,
                    ),
                    (*(*this).type_specific_data.deleter()).data,
                );
                break 'body;
            }
            // JSArrayBuffer backing store. Deallocate through the embedder's allocator.
            let allocator = Self::get_v8_api_array_buffer_allocator(this);
            if FlagValues::TRACE_BACKING_STORE.to_bool() {
                print_f(
                    c"BS:free   bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                    rt::va!(
                        this,
                        (*this).buffer_start,
                        Self::byte_length(this, MEMORY_ORDER_RELAXED),
                        (*this).byte_capacity
                    ),
                );
            }
            ((**(allocator as *const *const ArrayBufferAllocatorVtable)).free)(
                allocator,
                (*this).buffer_start,
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).byte_length.base.base,
                ),
            );
        }
        TypeSpecificData::destroy(&raw mut (*this).type_specific_data);
        weak_ptr::<PageAllocator>::destroy(&raw mut (*this).page_allocator);
    }
}

impl BackingStore {
    /// Allocate an array buffer backing store using the default method,
    /// which currently is the embedder-provided array buffer allocator.
    /// Allocate a backing store using the array buffer allocator from the embedder.
    pub unsafe fn allocate(
        isolate: *mut Isolate,
        byte_length: usize,
        shared: SharedFlag,
        initialized: InitializedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let mut buffer_start: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let allocator = Isolate::array_buffer_allocator(isolate);
        check_not_null!(allocator, c"(allocator) != nullptr");
        if byte_length > ((**(allocator as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(allocator) {
            return unique_ptr::new();
        }
        if byte_length != 0 {
            let counters = Isolate::counters(isolate);
            let mb_length = (byte_length / MB as usize) as i32;
            if mb_length > 0 {
                Histogram::add_sample(Counters::array_buffer_big_allocations(counters), mb_length);
            }
            let allocate_buffer = AllocateClosure { allocator, initialized };
            {
                rt::temp!(t, function_3<usize, *mut rt::c_void>);
                buffer_start = Heap::allocate_external_backing_store(
                    Isolate::heap_mut(isolate),
                    {
                        function_3::<usize, *mut rt::c_void>::construct_2::<AllocateClosure>(t.p(), allocate_buffer);
                        t.live()
                    },
                    byte_length,
                );
            }
            if buffer_start.is_null() {
                // Allocation failed.
                Histogram::add_sample(Counters::array_buffer_new_size_failures(counters), mb_length);
                return unique_ptr::new();
            }
            // Check to catch use of a non-sandbox-compatible ArrayBufferAllocator.
            check_with_msg!(Sandbox::contains_void(IsolateGroup::sandbox(Isolate::isolate_group(isolate)), buffer_start), c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.");
        }
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            result,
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
        Self::set_page_allocator(
            result,
            IsolateGroup::get_backing_store_page_allocator(Isolate::isolate_group(isolate)),
        );
        if FlagValues::TRACE_BACKING_STORE.to_bool() {
            print_f(
                c"BS:alloc  bs=%p mem=%p (length=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), byte_length),
            );
        }
        Self::set_allocator_from_isolate(result, isolate);
        unique_ptr::with_p(result)
    }
}

impl AllocateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_length: usize) -> *mut rt::c_void {
        if !*InitializedFlag::to_bool(&raw const (*this).initialized) {
            return ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate_uninitialized)(
                (*this).allocator,
                byte_length,
            );
        }
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate)((*this).allocator, byte_length)
    }
}

impl BackingStore {
    /// Create a backing store that wraps existing allocated memory.
    pub unsafe fn wrap_allocation(
        allocation_base: *mut rt::c_void,
        allocation_length: usize,
        deleter: Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: *mut rt::c_void,
        shared: SharedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let is_empty_deleter =
            rt::fn_address(deleter)
                == rt::fn_address(rt::fn_from_word::<
                    Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)>,
                >(address_of__ZN2v812BackingStore12EmptyDeleterEPvmS1_() as usize));
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            result,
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
        *(*result).type_specific_data.deleter() = DeleterInfo { callback: deleter, data: deleter_data };
        if FlagValues::TRACE_BACKING_STORE.to_bool() {
            print_f(
                c"BS:wrap   bs=%p mem=%p (length=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), Self::byte_length(result, MEMORY_ORDER_RELAXED)),
            );
        }
        unique_ptr::with_p(result)
    }
}
