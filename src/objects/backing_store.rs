// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/backing-store.cc, src/objects/backing-store.h

use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_internal::{GB, MB, ManagedTypeId, managed_type_id};
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_EnumSet_Flag_u16_0, __atomic_base_ForceState_0,
    __atomic_base_usize_0, atomic_EnumSet_Flag_u16,
};
use crate::lib::__atomic::memory_order::{memory_order, memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__atomic::support::__cxx_atomic_impl_ForceState;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__hash_table::__hash_iterator_0910;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_BackingStore_43bf7;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_MutexGuard};
use crate::lib::__utility::pair::pair_const_void_ptr_c98d;
use crate::lib::__vector::vector::{__Cr_vector_Isolate_ptr_e5309, __Cr_vector_shared_ptr_BackingStore_ac584};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_const_void_ptr_605c};
use crate::opaque::{
    CustomDeleterTag, EmptyDeleterTag, HasGuardRegionsTag, HeapObjectSizeTag, ImmutableFlagTag, InitializedFlagTag,
    ResizableFlagTag, SharedFlagTag,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::common::globals::{allocation_type, garbage_collection_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{
    TryCast_JSArrayBuffer_dde0, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Union_JSArrayBuffer_Undefined, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::{ReadOnlyRoots, root_index};
use crate::src::sandbox::sandbox::{EmptyBackingStoreBuffer, Sandbox};
use crate::src::trap_handler::handler_outside::{RegisterCoveredMemory, UnregisterCoveredMemory};
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::utils::allocation::{
    AllocatePageSize, AllocatePages, FreePages, GetPlatformPageAllocator, SetPermissions_void_ptr,
};
use crate::src::utils::utils::{PrintF, RoundUpToPageSize};
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_engine::WasmEngine;
use crate::src::wasm::wasm_limits::kMaxMemory64Size;
use crate::src::wasm::wasm_objects::WasmMemoryObject;

pub const kFullGuardSize32: usize = 8 * GB as usize;

pub static next_backing_store_id_: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::new(__Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>> {
        base: __Cr___atomic_base_b8bb1::<u32> {
            base: __atomic_base_ForceState_0 {
                __a_: __cxx_atomic_impl_ForceState {
                    base: __Cr___cxx_atomic_base_impl_4cd1b::<u32> { __a_value: 1 },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
        _of: std::marker::PhantomData,
    });

/// Allocation results are reported to UMA
///
/// See wasm_memory_allocation_result in counters-definitions.h
pub type AllocationStatus = i32;
pub mod allocation_status {
    /// Succeeded on the first try
    pub const kSuccess: i32 = 0;
    /// Succeeded after garbage collection
    pub const kSuccessAfterRetry: i32 = 1;
    /// Failed because Wasm is at its address
    /// space limit
    pub const kAddressSpaceLimitReachedFailure: i32 = 2;
    /// Failed for an unknown reason
    pub const kOtherFailure: i32 = 3;
}

pub unsafe fn GetReservedRegion(
    has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
    wasm_memory: WasmMemoryFlag,
    buffer_start: *mut rt::c_void,
    byte_capacity: usize,
) -> AddressRegion {
    AddressRegion::new_usize(
        buffer_start as usize,
        BackingStore::GetWasmReservationSize(has_guard_regions, byte_capacity, wasm_memory),
    )
}

pub unsafe fn RecordStatus(isolate: *mut Isolate, status: AllocationStatus) {
    Histogram::AddSample(Counters::wasm_memory_allocation_result(Isolate::counters(isolate)), status);
}

impl BackingStore {
    /// Return the size of the reservation needed for a wasm backing store.
    pub unsafe fn GetWasmReservationSize(
        has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
        byte_capacity: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> usize {
        let is_wasm_memory64 = wasm_memory == wasm_memory_flag::kWasmMemory64;
        if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&raw const has_guard_regions) {
            if is_wasm_memory64 {
                return kMaxMemory64Size;
            } else {
                return kFullGuardSize32;
            }
        }
        byte_capacity
    }
}

/// The backing store for a Wasm shared memory remembers all the isolates
/// with which it has been shared, and serializes concurrent grow operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedWasmMemoryData {
    pub grow_mutex_: Mutex,
    pub isolates_: __Cr_vector_Isolate_ptr_e5309,
}

impl SharedWasmMemoryData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).grow_mutex_);
        (*this).isolates_ = __Cr_vector_Isolate_ptr_e5309::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Isolate_ptr_e5309::__Cr_dtor_6810b(&raw mut (*this).isolates_);
        Mutex::dtor(&raw mut (*this).grow_mutex_);
    }
}

impl BackingStore {
    pub unsafe fn ctor(
        this: *mut Self,
        buffer_start: *mut rt::c_void,
        byte_length: usize,
        max_byte_length: usize,
        byte_capacity: usize,
        shared: StrongAlias<SharedFlagTag, bool>,
        resizable: StrongAlias<ResizableFlagTag, bool>,
        immutable: StrongAlias<ImmutableFlagTag, bool>,
        wasm_memory: WasmMemoryFlag,
        has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
        custom_deleter: StrongAlias<CustomDeleterTag, bool>,
        empty_deleter: StrongAlias<EmptyDeleterTag, bool>,
    ) {
        (*this).buffer_start_ = buffer_start;
        (*this).byte_length_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(byte_length);
        (*this).max_byte_length_ = max_byte_length;
        (*this).byte_capacity_ = byte_capacity;
        (*this).id_ = __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
            next_backing_store_id_.p() as *mut __Cr___atomic_base_b8bb1<u32>,
            1,
            memory_order_seq_cst,
        );
        (*this).page_allocator_ = weak_ptr::<PageAllocator>::new();
        (*this).type_specific_data_ = BackingStore_TypeSpecificData::new();
        (*this).flags_ = atomic_EnumSet_Flag_u16::__Cr_new_8e648();
        let is_wasm_memory = wasm_memory != wasm_memory_flag::kNotWasm;
        let is_wasm_memory64 = wasm_memory == wasm_memory_flag::kWasmMemory64;
        // TODO(v8:11111): RAB / GSAB - Wasm integration.
        // TODO(1445003): Demote to a DCHECK once we found the issue.
        // Wasm memory should never be empty (== zero capacity). Otherwise
        // {JSArrayBuffer::Attach} would replace it by the {EmptyBackingStore} and we
        // loose information.
        // This is particularly important for shared Wasm memory.
        rt::check!(!is_wasm_memory || byte_capacity != 0, V8_Fatal, c"is_wasm_memory implies byte_capacity != 0");
        let mut flags = EnumSet::<BackingStore_Flag, u16>::base_new_6b22a();
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kIsShared);
        }
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kIsResizableByJs);
        }
        if *StrongAlias::<ImmutableFlagTag, bool>::to_bool_ref(&raw const immutable) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kIsImmutable);
        }
        if is_wasm_memory {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kIsWasmMemory);
        }
        if is_wasm_memory64 {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kIsWasmMemory64);
        }
        if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&raw const has_guard_regions) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kHasGuardRegions);
        }
        if *StrongAlias::<CustomDeleterTag, bool>::to_bool_ref(&raw const custom_deleter) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kCustomDeleter);
        }
        if *StrongAlias::<EmptyDeleterTag, bool>::to_bool_ref(&raw const empty_deleter) {
            EnumSet::<BackingStore_Flag, u16>::Add_Flag(&raw mut flags, Self::kEmptyDeleter);
        }
        __atomic_base_EnumSet_Flag_u16_0::store(&raw mut (*this).flags_.base, flags, memory_order_relaxed);
    }

    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            GlobalBackingStoreRegistry::Unregister(this);
            let _clear_shared_allocator = rt::scoped(BackingStore_dtor_ClearSharedAllocator { bs: this });
            if (*this).buffer_start_.is_null() {
                break 'body;
            }
            let FreeResizableMemory = BackingStore_dtor_Lambda { this_: this };
            if Self::is_wasm_memory(this) {
                let reservation_size = Self::GetWasmReservationSize(
                    Self::has_guard_regions(this),
                    (*this).byte_capacity_,
                    Self::wasm_memory_flag(this),
                );
                if FlagValues::trace_backing_store.to_bool() {
                    PrintF(
                        c"BSw:free  bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".as_ptr(),
                        rt::va!(
                            this,
                            (*this).buffer_start_,
                            Self::byte_length(this, memory_order_relaxed),
                            (*this).byte_capacity_,
                            reservation_size
                        ),
                    );
                }
                if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&Self::has_guard_regions(this)) {
                    UnregisterCoveredMemory((*this).buffer_start_ as usize, reservation_size);
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(this)) {
                    // Deallocate the list of attached memory objects.
                    let shared_data = Self::get_shared_wasm_memory_data(this);
                    if !shared_data.is_null() {
                        SharedWasmMemoryData::dtor(shared_data);
                        rt::operator_delete(shared_data as *mut rt::c_void);
                    }
                }
                // Wasm memories are always allocated through the page allocator.
                BackingStore_dtor_Lambda::call(&raw const FreeResizableMemory);
                break 'body;
            }
            if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&Self::is_resizable_by_js(this)) {
                BackingStore_dtor_Lambda::call(&raw const FreeResizableMemory);
                break 'body;
            }
            if Self::custom_deleter(this) {
                if FlagValues::trace_backing_store.to_bool() {
                    PrintF(
                        c"BS:custom deleter bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                        rt::va!(
                            this,
                            (*this).buffer_start_,
                            Self::byte_length(this, memory_order_relaxed),
                            (*this).byte_capacity_
                        ),
                    );
                }
                rt::known((*(*this).type_specific_data_.deleter()).callback)(
                    (*this).buffer_start_,
                    __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base),
                    (*(*this).type_specific_data_.deleter()).data,
                );
                break 'body;
            }
            // JSArrayBuffer backing store. Deallocate through the embedder's allocator.
            let allocator = Self::get_v8_api_array_buffer_allocator(this);
            if FlagValues::trace_backing_store.to_bool() {
                PrintF(
                    c"BS:free   bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                    rt::va!(
                        this,
                        (*this).buffer_start_,
                        Self::byte_length(this, memory_order_relaxed),
                        (*this).byte_capacity_
                    ),
                );
            }
            ((**(allocator as *const *const ArrayBuffer_Allocator_vtable)).Free)(
                allocator,
                (*this).buffer_start_,
                __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base),
            );
        }
        BackingStore_TypeSpecificData::dtor(&raw mut (*this).type_specific_data_);
        weak_ptr::<PageAllocator>::dtor(&raw mut (*this).page_allocator_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_dtor_ClearSharedAllocator {
    pub bs: *mut BackingStore,
}

impl rt::Destroy for BackingStore_dtor_ClearSharedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackingStore_dtor_ClearSharedAllocator) {
        BackingStore_dtor_ClearSharedAllocator::dtor(this)
    }
}

impl BackingStore_dtor_ClearSharedAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !BackingStore::holds_shared_ptr_to_allocator((*this).bs) {
            return;
        }
        shared_ptr::<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>::dtor(
            &raw mut (*(*this).bs).type_specific_data_.v8_api_array_buffer_allocator_shared,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_dtor_Lambda {
    pub this_: *mut BackingStore,
}

impl BackingStore_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let region = GetReservedRegion(
            BackingStore::has_guard_regions((*this).this_),
            BackingStore::wasm_memory_flag((*this).this_),
            (*(*this).this_).buffer_start_,
            (*(*this).this_).byte_capacity_,
        );
        if !region.is_empty() && !(*(*this).this_).page_allocator_.expired() {
            let mut page_allocator = weak_ptr::<PageAllocator>::lock(&raw const (*(*this).this_).page_allocator_);
            let _page_allocator = rt::guard(&raw mut page_allocator);
            FreePages(page_allocator.get(), region.begin() as *mut rt::c_void, region.size());
        }
    }
}

impl BackingStore {
    /// Allocate an array buffer backing store using the default method,
    /// which currently is the embedder-provided array buffer allocator.
    /// Allocate a backing store using the array buffer allocator from the embedder.
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        byte_length: usize,
        shared: StrongAlias<SharedFlagTag, bool>,
        initialized: StrongAlias<InitializedFlagTag, bool>,
    ) -> __Cr_unique_ptr_BackingStore_43bf7 {
        let mut buffer_start: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let allocator = Isolate::array_buffer_allocator(isolate);
        rt::check!(!allocator.is_null(), V8_Fatal, c"(allocator) != nullptr");
        if byte_length > ((**(allocator as *const *const ArrayBuffer_Allocator_vtable)).MaxAllocationSize)(allocator) {
            return __Cr_unique_ptr_BackingStore_43bf7::new_157();
        }
        if byte_length != 0 {
            let counters = Isolate::counters(isolate);
            let mb_length = (byte_length / MB as usize) as i32;
            if mb_length > 0 {
                Histogram::AddSample(Counters::array_buffer_big_allocations(counters), mb_length);
            }
            let allocate_buffer = BackingStore_Allocate_Lambda { allocator, initialized };
            {
                rt::temp!(t_1, __Cr_function_8eaa9<usize, *mut rt::c_void>);
                buffer_start = Heap::AllocateExternalBackingStore(
                    Isolate::heap(isolate),
                    {
                        __Cr_function_8eaa9::<usize, *mut rt::c_void>::__Cr_ctor_Lambda_void_Lambda_647_1322b(
                            t_1.p(),
                            allocate_buffer,
                        );
                        t_1.live()
                    },
                    byte_length,
                );
            }
            if buffer_start.is_null() {
                // Allocation failed.
                Histogram::AddSample(Counters::array_buffer_new_size_failures(counters), mb_length);
                return __Cr_unique_ptr_BackingStore_43bf7::new_157();
            }
            // Check to catch use of a non-sandbox-compatible ArrayBufferAllocator.
            rt::check!(Sandbox::Contains_void_ptr(IsolateGroup::sandbox(Isolate::isolate_group(isolate)), buffer_start), V8_Fatal, c"When the V8 Sandbox is enabled, ArrayBuffer backing stores must be allocated inside the sandbox address space. Please use an appropriate ArrayBuffer::Allocator to allocate these buffers, or disable the sandbox.");
        }
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            result,
            /* start */ buffer_start,
            /* length */ byte_length,
            /* max length */ byte_length,
            /* capacity */ byte_length,
            shared,
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(false),
            wasm_memory_flag::kNotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<CustomDeleterTag, bool>::base_new_T_68e01(false),
            StrongAlias::<EmptyDeleterTag, bool>::base_new_T_68e01(false),
        );
        Self::set_page_allocator(result, IsolateGroup::GetBackingStorePageAllocator(Isolate::isolate_group(isolate)));
        if FlagValues::trace_backing_store.to_bool() {
            PrintF(
                c"BS:alloc  bs=%p mem=%p (length=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), byte_length),
            );
        }
        Self::SetAllocatorFromIsolate(result, isolate);
        __Cr_unique_ptr_BackingStore_43bf7::new_165(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_Allocate_Lambda {
    pub allocator: *mut ArrayBuffer_Allocator,
    pub initialized: StrongAlias<InitializedFlagTag, bool>,
}

impl BackingStore_Allocate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_length: usize) -> *mut rt::c_void {
        if !*StrongAlias::<InitializedFlagTag, bool>::to_bool_ref(&raw const (*this).initialized) {
            return ((**((*this).allocator as *const *const ArrayBuffer_Allocator_vtable)).AllocateUninitialized)(
                (*this).allocator,
                byte_length,
            );
        }
        ((**((*this).allocator as *const *const ArrayBuffer_Allocator_vtable)).Allocate)((*this).allocator, byte_length)
    }
}

impl BackingStore {
    pub unsafe fn SetAllocatorFromIsolate(this: *mut Self, isolate: *mut Isolate) {
        {
            let mut allocator_shared = Isolate::array_buffer_allocator_shared(isolate);
            let _allocator_shared = rt::guard(&raw mut allocator_shared);
            if allocator_shared.__Cr_to_bool_const_8afed() {
                Self::set_flag(this, Self::kHoldsSharedPtrToAllocater);
                rt::new_at(
                    &raw mut (*this).type_specific_data_.v8_api_array_buffer_allocator_shared,
                    shared_ptr::<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>::__Cr_new_T_8c1f9(
                        &raw mut allocator_shared,
                    ),
                );
            } else {
                *(*this).type_specific_data_.v8_api_array_buffer_allocator() = Isolate::array_buffer_allocator(isolate);
            }
        }
    }

    /// Tries to allocate `maximum_pages` of memory and commit `initial_pages`.
    ///
    /// If {isolate} is not null, initial failure to allocate the backing store may
    /// trigger GC, after which the allocation is retried. If {isolate} is null, no
    /// GC will be triggered.
    pub unsafe fn TryAllocateAndPartiallyCommitMemory(
        mut isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        mut page_size: usize,
        initial_pages: usize,
        mut maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: StrongAlias<SharedFlagTag, bool>,
        has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
    ) -> __Cr_unique_ptr_BackingStore_43bf7 {
        // Enforce engine limitation on the maximum number of pages.
        if maximum_pages > rt::div(usize::MAX, page_size) {
            return __Cr_unique_ptr_BackingStore_43bf7::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Cannot reserve 0 pages on some OSes.
        if maximum_pages == 0 {
            maximum_pages = 1;
        }
        if FlagValues::trace_backing_store.to_bool() {
            PrintF(c"BSw:try   %zu pages, %zu max\n".as_ptr(), rt::va!(initial_pages, maximum_pages));
        }
        let is_wasm_memory = wasm_memory != wasm_memory_flag::kNotWasm;
        // For accounting purposes, whether a GC was necessary.
        let mut did_retry = false;
        let gc_retry = BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_328 {
            isolate: &raw mut isolate,
            did_retry: &raw mut did_retry,
        };
        let byte_capacity = maximum_pages.wrapping_mul(page_size);
        let mut reservation_size = Self::GetWasmReservationSize(has_guard_regions, byte_capacity, wasm_memory);
        // --------------------------------------------------------------------------
        // Allocate pages (inaccessible by default).
        // --------------------------------------------------------------------------
        let mut allocation_base: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let group: *mut IsolateGroup =
            if !isolate.is_null() { Isolate::isolate_group(isolate) } else { IsolateGroup::current() };
        let mut page_allocator_shared_ptr =
            weak_ptr::<PageAllocator>::lock(&rt::scoped(IsolateGroup::GetBackingStorePageAllocator(group)).0);
        let _page_allocator_shared_ptr = rt::guard(&raw mut page_allocator_shared_ptr);
        let mut page_allocator = page_allocator_shared_ptr.get();
        let allocate_pages = BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366 {
            allocation_base: &raw mut allocation_base,
            page_allocator: &raw mut page_allocator,
            reservation_size: &raw mut reservation_size,
            page_size: &raw mut page_size,
        };
        if !BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_328::internal_call_Lambda_Lambda_ref_const_328_9c9f6(
            &raw const gc_retry,
            &raw const allocate_pages,
        ) {
            // Page allocator could not reserve enough pages.
            if !isolate.is_null() {
                RecordStatus(isolate, allocation_status::kOtherFailure);
            }
            if FlagValues::trace_backing_store.to_bool() {
                PrintF(c"BSw:try   failed to allocate pages\n".as_ptr(), rt::va!());
            }
            return __Cr_unique_ptr_BackingStore_43bf7::new_157();
        }
        let mut buffer_start = allocation_base as *mut u8;
        // --------------------------------------------------------------------------
        // Commit the initial pages (allow read/write).
        // --------------------------------------------------------------------------
        let mut committed_byte_length = initial_pages.wrapping_mul(page_size);
        let commit_memory = BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386 {
            committed_byte_length: &raw mut committed_byte_length,
            page_allocator: &raw mut page_allocator,
            buffer_start: &raw mut buffer_start,
        };
        if !BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_328::internal_call_Lambda_Lambda_ref_const_328_d0c2e(
            &raw const gc_retry,
            &raw const commit_memory,
        ) {
            if FlagValues::trace_backing_store.to_bool() {
                PrintF(
                    c"BSw:try   failed to set permissions (%p, %zu)\n".as_ptr(),
                    rt::va!(buffer_start, committed_byte_length),
                );
            }
            FreePages(page_allocator, allocation_base, reservation_size);
            // SetPermissions put us over the process memory limit.
            // We return an empty result so that the caller can throw an exception.
            return __Cr_unique_ptr_BackingStore_43bf7::new_157();
        }
        if !isolate.is_null() {
            RecordStatus(
                isolate,
                if did_retry { allocation_status::kSuccessAfterRetry } else { allocation_status::kSuccess },
            );
        }
        let resizable: StrongAlias<ResizableFlagTag, bool> = if is_wasm_memory {
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
        } else {
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(true)
        };
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            result,
            buffer_start as *mut rt::c_void,
            byte_length,
            max_byte_length,
            byte_capacity,
            shared,
            resizable,
            StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(false),
            wasm_memory,
            has_guard_regions,
            StrongAlias::<CustomDeleterTag, bool>::base_new_T_68e01(false),
            StrongAlias::<EmptyDeleterTag, bool>::base_new_T_68e01(false),
        );
        if page_allocator_shared_ptr.__Cr_to_bool_const_8afed() {
            Self::set_page_allocator(result, weak_ptr::<PageAllocator>::new_T_1172(page_allocator_shared_ptr));
        }
        if FlagValues::trace_backing_store.to_bool() {
            PrintF(
                c"BSw:alloc bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), byte_length, byte_capacity, reservation_size),
            );
        }
        __Cr_unique_ptr_BackingStore_43bf7::new_165(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_328 {
    pub isolate: *mut *mut Isolate,
    /// Collect garbage and retry.
    pub did_retry: *mut bool,
}

impl BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_328 {
    #[inline]
    pub unsafe fn internal_call_Lambda_Lambda_ref_const_328_9c9f6(
        this: *const Self,
        fn_: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    ) -> bool {
        if BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366::call(fn_) {
            return true;
        }
        if (*(*this).isolate).is_null() {
            return false;
        }
        // Collect garbage and retry.
        *(*this).did_retry = true;
        HeapAllocator::RetryCustomAllocate(
            Heap::allocator(Isolate::heap(*(*this).isolate)),
            FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_c4f0e(fn_),
            allocation_type::kOld,
            garbage_collection_reason::kAllocationFailure,
        )
    }

    #[inline]
    pub unsafe fn internal_call_Lambda_Lambda_ref_const_328_d0c2e(
        this: *const Self,
        fn_: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
    ) -> bool {
        if BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386::call(fn_) {
            return true;
        }
        if (*(*this).isolate).is_null() {
            return false;
        }
        // Collect garbage and retry.
        *(*this).did_retry = true;
        HeapAllocator::RetryCustomAllocate(
            Heap::allocator(Isolate::heap(*(*this).isolate)),
            FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_f0e59(fn_),
            allocation_type::kOld,
            garbage_collection_reason::kAllocationFailure,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366 {
    pub allocation_base: *mut *mut rt::c_void,
    pub page_allocator: *mut *mut PageAllocator,
    pub reservation_size: *mut usize,
    pub page_size: *mut usize,
}

impl BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        *(*this).allocation_base = AllocatePages(
            *(*this).page_allocator,
            *(*this).reservation_size,
            *(*this).page_size,
            PageAllocator::kNoAccess,
            PageAllocator_AllocationHint::new(),
        );
        !(*(*this).allocation_base).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386 {
    pub committed_byte_length: *mut usize,
    pub page_allocator: *mut *mut PageAllocator,
    pub buffer_start: *mut *mut u8,
}

impl BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        *(*this).committed_byte_length == 0
            || SetPermissions_void_ptr(
                *(*this).page_allocator,
                *(*this).buffer_start as *mut rt::c_void,
                *(*this).committed_byte_length,
                PageAllocator::kReadWrite,
            )
    }
}

impl BackingStore {
    /// Allocate the backing store for a Wasm memory.
    /// Allocate a backing store for a Wasm memory. Always use the page allocator
    /// and add guard regions.
    pub unsafe fn AllocateWasmMemory(
        isolate: *mut Isolate,
        initial_pages: usize,
        maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> __Cr_unique_ptr_BackingStore_43bf7 {
        // Wasm pages must be a multiple of the allocation page size.
        let is_wasm_memory64 = wasm_memory == wasm_memory_flag::kWasmMemory64;
        let has_guard_regions = StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(
            IsTrapHandlerEnabled()
                && (wasm_memory == wasm_memory_flag::kWasmMemory32
                    || (is_wasm_memory64 && (*v8_flags.p()).wasm_memory64_trap_handling.to_bool())),
        );
        let TryAllocate =
            BackingStore_AllocateWasmMemory_Lambda { isolate, initial_pages, wasm_memory, shared, has_guard_regions };
        let mut backing_store = BackingStore_AllocateWasmMemory_Lambda::call(&raw const TryAllocate, maximum_pages);
        let _backing_store = rt::guard(&raw mut backing_store);
        // With guard regions we always reserved a fixed
        // number of pages.
        if !backing_store.to_bool()
            && !*StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&raw const has_guard_regions)
            && maximum_pages.wrapping_sub(initial_pages) >= 4
        {
            // Retry with smaller maximum pages at each retry.
            let delta = maximum_pages.wrapping_sub(initial_pages) / 4;
            let sizes: [usize; 4] = [
                maximum_pages.wrapping_sub(delta),
                maximum_pages.wrapping_sub(2usize.wrapping_mul(delta)),
                maximum_pages.wrapping_sub(3usize.wrapping_mul(delta)),
                initial_pages,
            ];
            for reduced_maximum_pages in rt::values_in(&raw const sizes) {
                __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                    &raw mut backing_store,
                    &mut rt::scoped(BackingStore_AllocateWasmMemory_Lambda::call(
                        &raw const TryAllocate,
                        reduced_maximum_pages,
                    ))
                    .0,
                );
                if backing_store.to_bool() {
                    break;
                }
            }
        }
        if backing_store.to_bool()
            && *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&raw const has_guard_regions)
        {
            let reservation_size = Self::GetWasmReservationSize(
                Self::has_guard_regions(backing_store.op_arrow()),
                Self::byte_capacity(backing_store.op_arrow()),
                Self::wasm_memory_flag(backing_store.op_arrow()),
            );
            if !RegisterCoveredMemory(Self::buffer_start(backing_store.op_arrow()) as usize, reservation_size) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"Failed to register memory with the trap handler".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
        }
        core::mem::forget(_backing_store);
        backing_store
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_AllocateWasmMemory_Lambda {
    pub isolate: *mut Isolate,
    pub initial_pages: usize,
    pub wasm_memory: WasmMemoryFlag,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
}

impl BackingStore_AllocateWasmMemory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, maximum_pages: usize) -> __Cr_unique_ptr_BackingStore_43bf7 {
        let mut result = BackingStore::TryAllocateAndPartiallyCommitMemory(
            (*this).isolate,
            (*this).initial_pages.wrapping_mul(kWasmPageSize),
            maximum_pages.wrapping_mul(kWasmPageSize),
            kWasmPageSize,
            (*this).initial_pages,
            maximum_pages,
            (*this).wasm_memory,
            (*this).shared,
            (*this).has_guard_regions,
        );
        let _result = rt::guard(&raw mut result);
        if result.to_bool() && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*this).shared) {
            let p_1 = rt::operator_new(size_of::<SharedWasmMemoryData>()) as *mut SharedWasmMemoryData;
            *p_1 = rt::zeroed!(SharedWasmMemoryData);
            SharedWasmMemoryData::ctor(p_1);
            *(*result.op_arrow()).type_specific_data_.shared_wasm_memory_data() = p_1;
        }
        core::mem::forget(_result);
        result
    }
}

impl BackingStore {
    /// Allocate a new, larger, backing store for this Wasm memory and copy the
    /// contents of this backing store into it.
    pub unsafe fn CopyWasmMemory(
        this: *mut Self,
        isolate: *mut Isolate,
        new_pages: usize,
        max_pages: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> __Cr_unique_ptr_BackingStore_43bf7 {
        // Note that we could allocate uninitialized to save initialization cost here,
        // but since Wasm memories are allocated by the page allocator, the zeroing
        // cost is already built-in.
        let mut new_backing_store =
            Self::AllocateWasmMemory(isolate, new_pages, max_pages, wasm_memory, Self::is_shared(this));
        let _new_backing_store = rt::guard(&raw mut new_backing_store);
        if !new_backing_store.to_bool()
            || !base_op_eq_T_T_b5b25::<HasGuardRegionsTag>(
                Self::has_guard_regions(new_backing_store.op_arrow()),
                Self::has_guard_regions(this),
            )
        {
            return __Cr_unique_ptr_BackingStore_43bf7::new_157();
        }
        if __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base) > 0 {
            // If the allocation was successful, then the new buffer must be at least
            // as big as the old one.
            rt::memcpy(
                Self::buffer_start(new_backing_store.op_arrow()),
                (*this).buffer_start_,
                __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base),
            );
        }
        __Cr_unique_ptr_BackingStore_43bf7::new(&raw mut new_backing_store)
    }

    /// Attempt to grow this backing store in place.
    /// Try to grow the size of a wasm memory in place, without realloc + copy.
    /// Returns the previous number of pages on success.
    pub unsafe fn GrowWasmMemoryInPlace(
        this: *mut Self,
        isolate: *mut Isolate,
        delta_pages: usize,
        mut max_pages: usize,
        mode: GrowMode,
    ) -> __Cr_optional_15d95<usize> {
        // This function grows wasm memory by
        // * changing the permissions of additional {delta_pages} pages to kReadWrite;
        // * increment {byte_length_};
        //
        // Concurrent grows of shared Wasm memory are serialized via {grow_mutex_} in
        // {SharedWasmMemoryData}. Without serialization, a racing grow could set
        // {kReadWrite} permissions on pages beyond {byte_length_} and then fail if
        // another grow succeeded in between and caused it to exceed {max_pages},
        // leaving out-of-bounds pages accessible to Wasm trap-handler loads/stores
        // and potentially non-zeroed for subsequent grows.
        //
        // The result of this function is the {byte_length_} before growing in pages.
        // The result of this function appears like the result of an RMW-update on
        // {byte_length_}, i.e. two concurrent calls to this function will result in
        // different return values if {delta_pages} != 0.
        //
        // Invariants:
        // * Permissions are always set incrementally, i.e. for any page {b} with
        //   kReadWrite permission, all pages between the first page {a} and page {b}
        //   also have kReadWrite permission.
        // * {byte_length_} is always lower or equal than the amount of memory with
        //   permissions set to kReadWrite;
        //     * This is guaranteed by incrementing {byte_length_} after changing the
        //       permissions.
        max_pages = max_pages.min((*this).byte_capacity_ / kWasmPageSize);
        let mut mutex_guard = optional_MutexGuard::__Cr_new_5e35f();
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(this)) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut mutex_guard,
                &mut &raw mut (*Self::get_shared_wasm_memory_data(this)).grow_mutex_,
            );
        }
        let old_length = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).byte_length_.base.base,
            memory_order_seq_cst,
        );
        let current_pages = old_length / kWasmPageSize;
        // Check if we have exceeded the supplied maximum.
        if mode == grow_mode::kGrowBy && delta_pages > max_pages.wrapping_sub(current_pages) {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        let new_pages: usize =
            if mode == grow_mode::kGrowTo { delta_pages } else { current_pages.wrapping_add(delta_pages) };
        if new_pages <= current_pages {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(current_pages);
        }
        if new_pages > max_pages {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        let new_length = new_pages.wrapping_mul(kWasmPageSize);
        // Try to adjust the permissions on the memory.
        if !SetPermissions_void_ptr(
            GetPlatformPageAllocator(),
            (*this).buffer_start_,
            new_length,
            PageAllocator::kReadWrite,
        ) {
            // This is a nondeterministic failure; mark as such in the WasmEngine (for
            // differential fuzzing).
            WasmEngine::set_had_nondeterminism();
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        __atomic_base_usize_0::store(&raw mut (*this).byte_length_.base.base, new_length, memory_order_seq_cst);
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(current_pages)
    }

    /// Send asynchronous updates to attached memory objects in other isolates
    /// after the backing store has been grown. Memory objects in this
    /// isolate are updated synchronously.
    pub unsafe fn BroadcastSharedWasmMemoryGrow(this: *const Self, isolate: *mut Isolate) {
        GlobalBackingStoreRegistry::BroadcastSharedWasmMemoryGrow(isolate, this);
    }

    /// Remove all memory objects in the given isolate that refer to this
    /// backing store.
    pub unsafe fn RemoveSharedWasmMemoryObjects(isolate: *mut Isolate) { GlobalBackingStoreRegistry::Purge(isolate); }

    /// Update all shared memory objects in this isolate (after a grow operation).
    pub unsafe fn UpdateSharedWasmMemoryObjects(isolate: *mut Isolate) {
        GlobalBackingStoreRegistry::UpdateSharedWasmMemoryObjects(isolate);
    }

    /// The IsResizableByJs flag is set for backing stores for a resizable
    /// ArrayBuffer or a WebAssembly.Memory that exposes its buffer as resizable
    /// ArrayBuffer.
    ///
    /// For backing stores of ArrayBuffers that are not Wasm memories, the flag
    /// never changes. It always matches whether ArrayBuffers backed by it are
    /// resizable.
    ///
    /// For unshared Wasm memories, this flag may change. WebAssembly.Memory
    /// instances are born with their buffers exposed as fixed-length ArrayBuffers
    /// (for backwards compat), but may transition to exposing their buffers as
    /// resizable. It always matches whether the ArrayBuffer it backs is resizable,
    /// since unshared ArrayBuffers never alias the same BackingStore.
    ///
    /// For shared Wasm memories, this field never changes, but may differ from the
    /// value of the is_resizable_by_js field of SharedArrayBuffers it backs.
    /// WebAssembly.Memory can create multiple SharedArrayBuffers backed by the
    /// same BackingStore, some of which are exposed as growable, and some of which
    /// as fixed-length.
    pub unsafe fn MakeWasmMemoryResizableByJS(this: *mut Self, resizable: StrongAlias<ResizableFlagTag, bool>) {
        // Shared memory does not update this flag, because different ABs may share
        // the backing store but with different resizability.
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const resizable) {
            Self::set_flag(this, Self::kIsResizableByJs);
        } else {
            Self::clear_flag(this, Self::kIsResizableByJs);
        }
    }

    /// Commit already reserved memory (for RAB backing stores (not shared)).
    pub unsafe fn ResizeInPlace(
        this: *mut Self,
        isolate: *mut Isolate,
        new_byte_length: usize,
    ) -> BackingStore_ResizeOrGrowResult {
        let page_size = AllocatePageSize();
        let mut new_committed_pages: usize = 0;
        let mut round_return_value =
            RoundUpToPageSize(new_byte_length, page_size, JSArrayBuffer::kMaxByteLength, &raw mut new_committed_pages);
        rt::check!(round_return_value, V8_Fatal, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        let _cmp = CmpLEImpl_usize_usize(new_byte_length, (*this).max_byte_length_);
        rt::check!(_cmp, V8_Fatal, c"new_byte_length <= max_byte_length_");
        if new_byte_length < __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base) {
            // Zero the memory so that in case the buffer is grown later, we have
            // zeroed the contents already. This is especially needed for the portion of
            // the memory we're not going to decommit below (since it belongs to a
            // committed page). In addition, we don't rely on all platforms always
            // zeroing decommitted-then-recommitted memory, but zero the memory
            // explicitly here.
            rt::memset(
                ((*this).buffer_start_ as *mut u8).add(new_byte_length) as *mut rt::c_void,
                0i32,
                __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base)
                    .wrapping_sub(new_byte_length),
            );
            // Check if we can un-commit some pages.
            let mut old_committed_pages: usize = 0;
            round_return_value = RoundUpToPageSize(
                __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base),
                page_size,
                JSArrayBuffer::kMaxByteLength,
                &raw mut old_committed_pages,
            );
            rt::check!(round_return_value, V8_Fatal, c"round_return_value");
            if new_committed_pages < old_committed_pages {
                let old_committed_length = old_committed_pages.wrapping_mul(page_size);
                if !SetPermissions_void_ptr(
                    GetPlatformPageAllocator(),
                    ((*this).buffer_start_ as *mut u8).add(new_committed_length) as *mut rt::c_void,
                    old_committed_length.wrapping_sub(new_committed_length),
                    PageAllocator::kNoAccess,
                ) {
                    return Self::kFailure;
                }
            }
            // Changing the byte length wouldn't strictly speaking be needed, since
            // the JSArrayBuffer already stores the updated length. This is to keep
            // the BackingStore and JSArrayBuffer in sync.
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
                &raw mut (*this).byte_length_,
                new_byte_length,
            );
            return Self::kSuccess;
        }
        if new_byte_length == __atomic_base_usize_0::to_usize(&raw const (*this).byte_length_.base.base) {
            // i::SetPermissions with size 0 fails on some platforms, so special
            // handling for the case byte_length_ == new_byte_length == 0 is required.
            return Self::kSuccess;
        }
        // Try to adjust the permissions on the memory.
        if !SetPermissions_void_ptr(
            GetPlatformPageAllocator(),
            (*this).buffer_start_,
            new_committed_length,
            PageAllocator::kReadWrite,
        ) {
            return Self::kFailure;
        }
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).byte_length_,
            new_byte_length,
        );
        Self::kSuccess
    }

    /// Commit already reserved memory (for GSAB backing stores (shared)).
    pub unsafe fn GrowInPlace(
        this: *mut Self,
        isolate: *mut Isolate,
        new_byte_length: usize,
    ) -> BackingStore_ResizeOrGrowResult {
        let page_size = AllocatePageSize();
        let mut new_committed_pages: usize = 0;
        let round_return_value =
            RoundUpToPageSize(new_byte_length, page_size, JSArrayBuffer::kMaxByteLength, &raw mut new_committed_pages);
        rt::check!(round_return_value, V8_Fatal, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        let _cmp = CmpLEImpl_usize_usize(new_byte_length, (*this).max_byte_length_);
        rt::check!(_cmp, V8_Fatal, c"new_byte_length <= max_byte_length_");
        // See comment in GrowWasmMemoryInPlace.
        // GrowableSharedArrayBuffer.prototype.grow can be called from several
        // threads. If two threads try to grow() in a racy way, the spec allows the
        // larger grow to throw also if the smaller grow succeeds first. The
        // implementation below doesn't throw in that case - instead, it retries and
        // succeeds. If the larger grow finishes first though, the smaller grow must
        // throw.
        let mut old_byte_length = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).byte_length_.base.base,
            memory_order_seq_cst,
        );
        loop {
            if new_byte_length < old_byte_length {
                // The caller checks for the new_byte_length < old_byte_length_ case. This
                // can only happen if another thread grew the memory after that.
                return Self::kRace;
            }
            if new_byte_length == old_byte_length {
                // i::SetPermissions with size 0 fails on some platforms, so special
                // handling for the case old_byte_length == new_byte_length == 0 is
                // required.
                return Self::kSuccess;
            }
            // Try to adjust the permissions on the memory.
            if !SetPermissions_void_ptr(
                GetPlatformPageAllocator(),
                (*this).buffer_start_,
                new_committed_length,
                PageAllocator::kReadWrite,
            ) {
                return Self::kFailure;
            }
            // compare_exchange_weak updates old_byte_length.
            if __atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).byte_length_.base.base,
                &raw mut old_byte_length,
                new_byte_length,
                memory_order_seq_cst,
            ) {
                // Successfully updated both the length and permissions.
                break;
            }
        }
        Self::kSuccess
    }

    /// Create a backing store that wraps existing allocated memory.
    pub unsafe fn WrapAllocation(
        allocation_base: *mut rt::c_void,
        allocation_length: usize,
        deleter: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: *mut rt::c_void,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> __Cr_unique_ptr_BackingStore_43bf7 {
        let is_empty_deleter = rt::fn_address(deleter)
            == rt::fn_address(
                crate::include::v8_array_buffer::BackingStore::EmptyDeleter
                    as unsafe fn(*mut rt::c_void, usize, *mut rt::c_void),
            );
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            result,
            /* start */ allocation_base,
            /* length */ allocation_length,
            /* max length */ allocation_length,
            /* capacity */ allocation_length,
            shared,
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(false),
            wasm_memory_flag::kNotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<CustomDeleterTag, bool>::base_new_T_68e01(true),
            StrongAlias::<EmptyDeleterTag, bool>::base_new_T_feac3(is_empty_deleter),
        );
        *(*result).type_specific_data_.deleter() =
            BackingStore_TypeSpecificData_DeleterInfo { callback: deleter, data: deleter_data };
        if FlagValues::trace_backing_store.to_bool() {
            PrintF(
                c"BS:wrap   bs=%p mem=%p (length=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), Self::byte_length(result, memory_order_relaxed)),
            );
        }
        __Cr_unique_ptr_BackingStore_43bf7::new_165(result)
    }

    /// Create an empty backing store.
    pub unsafe fn EmptyBackingStore(shared: StrongAlias<SharedFlagTag, bool>) -> __Cr_unique_ptr_BackingStore_43bf7 {
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            result,
            /* start */ std::ptr::null_mut::<rt::c_void>(),
            /* length */ 0,
            /* max length */ 0,
            /* capacity */ 0,
            shared,
            StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false),
            StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(false),
            wasm_memory_flag::kNotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
            StrongAlias::<CustomDeleterTag, bool>::base_new_T_68e01(false),
            StrongAlias::<EmptyDeleterTag, bool>::base_new_T_68e01(false),
        );
        __Cr_unique_ptr_BackingStore_43bf7::new_165(result)
    }

    /// Accessors for type-specific data.
    pub unsafe fn get_v8_api_array_buffer_allocator(this: *mut Self) -> *mut ArrayBuffer_Allocator {
        rt::check!(!Self::is_wasm_memory(this), V8_Fatal, c"!is_wasm_memory()");
        let array_buffer_allocator: *mut ArrayBuffer_Allocator = if Self::holds_shared_ptr_to_allocator(this) {
            (*this).type_specific_data_.v8_api_array_buffer_allocator_shared.get()
        } else {
            *(*this).type_specific_data_.v8_api_array_buffer_allocator()
        };
        rt::check!(!array_buffer_allocator.is_null(), V8_Fatal, c"(array_buffer_allocator) != nullptr");
        array_buffer_allocator
    }

    pub unsafe fn get_shared_wasm_memory_data(this: *const Self) -> *mut SharedWasmMemoryData {
        rt::check!(
            Self::is_wasm_memory(this) && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&Self::is_shared(this)),
            V8_Fatal,
            c"is_wasm_memory() && is_shared()"
        );
        let shared_wasm_memory_data = *(*this).type_specific_data_.shared_wasm_memory_data();
        rt::check!(!shared_wasm_memory_data.is_null(), V8_Fatal, c"shared_wasm_memory_data");
        shared_wasm_memory_data
    }
}

/// Implementation details of GlobalBackingStoreRegistry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalBackingStoreRegistryImpl {
    pub mutex_: Mutex,
    pub map_: unordered_map_const_void_ptr_605c,
}

impl GlobalBackingStoreRegistryImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).map_ = unordered_map_const_void_ptr_605c::new();
    }
}

pub static GetGlobalBackingStoreRegistryImpl_object: rt::Global<LeakyObject<GlobalBackingStoreRegistryImpl, 48>> =
    rt::Global::zeroed();

pub static GetGlobalBackingStoreRegistryImpl_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetGlobalBackingStoreRegistryImpl() -> *mut GlobalBackingStoreRegistryImpl {
    if GetGlobalBackingStoreRegistryImpl_object_guard.begin() {
        LeakyObject::<GlobalBackingStoreRegistryImpl, 48>::base_ctor_233_4ba4b(
            GetGlobalBackingStoreRegistryImpl_object.p(),
        );
        GetGlobalBackingStoreRegistryImpl_object_guard.end();
    }
    LeakyObject::<GlobalBackingStoreRegistryImpl, 48>::base_get_79fc9(GetGlobalBackingStoreRegistryImpl_object.p())
}

impl GlobalBackingStoreRegistry {
    /// Unregister a backing store in the global registry.
    pub unsafe fn Unregister(backing_store: *mut BackingStore) {
        if !BackingStore::globally_registered(backing_store) {
            return;
        }
        rt::check!(BackingStore::is_wasm_memory(backing_store), V8_Fatal, c"backing_store->is_wasm_memory()");
        let impl_ = GetGlobalBackingStoreRegistryImpl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex_));
        let result = unordered_map_const_void_ptr_605c::__Cr_find_T_df6a7(
            &raw mut (*impl_).map_,
            &BackingStore::buffer_start(backing_store) as *const *mut rt::c_void as *const *const rt::c_void,
        );
        if !__Cr_op_eq_T_T_95895::<*const rt::c_void, weak_ptr<BackingStore>>(
            result,
            unordered_map_const_void_ptr_605c::end(&raw mut (*impl_).map_),
        ) {
            unordered_map_const_void_ptr_605c::__Cr_erase_T_d10a5(&raw mut (*impl_).map_, result);
        }
        BackingStore::clear_flag(backing_store, BackingStore::kGloballyRegistered);
    }

    /// Purge any shared wasm memory lists that refer to this isolate.
    pub unsafe fn Purge(isolate: *mut Isolate) {
        // We need to keep a reference to all backing stores that are inspected
        // in the purging loop below. Otherwise, we might get a deadlock
        // if the temporary backing store reference created in the loop is
        // the last reference. In that case the destructor of the backing store
        // may try to take the &impl->mutex_ in order to unregister itself.
        let mut prevent_destruction_under_lock = __Cr_vector_shared_ptr_BackingStore_ac584::new();
        let _prevent_destruction_under_lock = rt::guard(&raw mut prevent_destruction_under_lock);
        let impl_ = GetGlobalBackingStoreRegistryImpl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex_));
        // Purge all entries in the map that refer to the given isolate.
        let mut begin_1 = unordered_map_const_void_ptr_605c::begin(&raw mut (*impl_).map_);
        let end_1 = unordered_map_const_void_ptr_605c::end(&raw mut (*impl_).map_);
        while !__Cr_op_eq_T_T_95895::<*const rt::c_void, weak_ptr<BackingStore>>(begin_1, end_1) {
            'next: {
                let entry = begin_1.op_deref();
                let mut backing_store = weak_ptr::<BackingStore>::lock(&raw const (*entry).second);
                let _backing_store = rt::guard(&raw mut backing_store);
                __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_emplace_back_T_1091_abcdb(
                    &raw mut prevent_destruction_under_lock,
                    &raw mut backing_store,
                );
                if !backing_store.__Cr_to_bool_const_8afed() {
                    // skip entries where weak ptr is null
                    break 'next;
                }
                rt::check!(
                    BackingStore::is_wasm_memory(backing_store.op_arrow()),
                    V8_Fatal,
                    c"backing_store->is_wasm_memory()"
                );
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(backing_store.op_arrow()))
                {
                    // skip non-shared memory
                    break 'next;
                }
                let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store.op_arrow());
                // Remove this isolate from the isolates list.
                let isolates = &raw mut (*shared_data).isolates_;
                let isolates_it = __Cr_find_T_T_T_232_a6d55::<Isolate>(
                    __Cr_vector_Isolate_ptr_e5309::begin(isolates),
                    __Cr_vector_Isolate_ptr_e5309::end(isolates),
                    &raw const isolate,
                );
                if !__Cr_op_eq_T_T_bc68b::<*mut Isolate>(isolates_it, __Cr_vector_Isolate_ptr_e5309::end(isolates)) {
                    *isolates_it.op_deref() = *__Cr_vector_Isolate_ptr_e5309::back(isolates);
                    __Cr_vector_Isolate_ptr_e5309::__Cr_pop_back_a6347(isolates);
                }
            }
            __hash_map_iterator::<__hash_iterator_0910>::op_inc(&raw mut begin_1);
        }
    }

    /// Adds the given memory object to the backing store's weak list
    /// of memory objects and registers the backing store if not yet registered
    /// (under the registry lock).
    pub unsafe fn AddSharedWasmMemoryObject(
        isolate: *mut Isolate,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
        memory_object: DirectHandle<WasmMemoryObject>,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        // Add to the weak array list of shared memory objects in the isolate.
        Isolate::AddSharedWasmMemory(isolate, memory_object);
        let impl_ = GetGlobalBackingStoreRegistryImpl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex_));
        // Register this backing store globally.
        if !BackingStore::globally_registered(backing_store.op_arrow())
            && !BackingStore::buffer_start(backing_store.op_arrow()).is_null()
        {
            if FlagValues::trace_backing_store.to_bool() {
                PrintF(
                    c"BS:reg    bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                    rt::va!(
                        backing_store.get(),
                        BackingStore::buffer_start(backing_store.op_arrow()),
                        BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
                        BackingStore::byte_capacity(backing_store.op_arrow())
                    ),
                );
            }
            let mut weak = weak_ptr::<BackingStore>::new_T_1172(backing_store);
            let _weak = rt::guard(&raw mut weak);
            let result = unordered_map_const_void_ptr_605c::insert_pair_const_void_ptr_c98d_ref(
                &raw mut (*impl_).map_,
                &mut rt::scoped(pair_const_void_ptr_c98d::new_void_ptr_900f(
                    BackingStore::buffer_start(backing_store.op_arrow()),
                    weak,
                ))
                .0,
            );
            rt::check!(result.second, V8_Fatal, c"result.second");
            BackingStore::set_flag(backing_store.op_arrow(), BackingStore::kGloballyRegistered);
        }
        // Add the isolate to the list of isolates sharing this backing store.
        let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store.op_arrow());
        let isolates = &raw mut (*shared_data).isolates_;
        let mut free_entry: i32 = -1;
        for i in 0..__Cr_vector_Isolate_ptr_e5309::size(isolates) {
            if *__Cr_vector_Isolate_ptr_e5309::op_index(isolates, i) == isolate {
                return;
            }
            if (*__Cr_vector_Isolate_ptr_e5309::op_index(isolates, i)).is_null() {
                free_entry = i as i32;
            }
        }
        if free_entry >= 0 {
            *__Cr_vector_Isolate_ptr_e5309::op_index(isolates, free_entry as usize) = isolate;
        } else {
            __Cr_vector_Isolate_ptr_e5309::__Cr_push_back_T_7444b(isolates, isolate);
        }
    }

    /// Broadcast updates to all attached memory objects.
    pub unsafe fn BroadcastSharedWasmMemoryGrow(isolate: *mut Isolate, backing_store: *const BackingStore) {
        {
            let impl_ = GetGlobalBackingStoreRegistryImpl();
            // The global lock protects the list of isolates per backing store.
            let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex_));
            let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store);
            for other in rt::values(
                __Cr_vector_Isolate_ptr_e5309::begin(&raw mut (*shared_data).isolates_).__i_,
                __Cr_vector_Isolate_ptr_e5309::end(&raw mut (*shared_data).isolates_).__i_,
            ) {
                if other == isolate {
                    continue;
                }
                StackGuard::RequestGrowSharedMemory(Isolate::stack_guard(other));
            }
        }
        // Update memory objects in this isolate.
        Self::UpdateSharedWasmMemoryObjects(isolate);
    }

    /// Update all shared memory objects in the given isolate.
    pub unsafe fn UpdateSharedWasmMemoryObjects(isolate: *mut Isolate) {
        // We call here from the stack guard at loop back edges, where we don't want
        // GC to get in the way of loop-related compiler optimizations.
        // TODO(clemensb): This prevents us from updating the external memory via
        // memory_object->managed_backing_store()->UpdateEstimatedSize(...). Hence we
        // report too little memory for shared memory in other isolates. We might need
        // a second interrupt type just for updating the external memory.
        let shared_wasm_memories = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakArrayList>(
            Isolate::root(isolate, root_index::kSharedWasmMemories),
            SourceLocation::CurrentIfDebug(),
        );
        let shared_wasm_memories_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut WeakArrayList::length(shared_wasm_memories.op_arrow()),
        );
        for i in 0..shared_wasm_memories_len {
            let mut obj = Tagged_HeapObject::new();
            if !WeakArrayList::Get(shared_wasm_memories.op_arrow(), i)
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut obj,
                )
            {
                continue;
            }
            let memory_object = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmMemoryObject>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            let mut shared_ab = internal_Tagged_c3d49::<JSArrayBuffer, Tagged_HeapObject>::new();
            if TryCast_JSArrayBuffer_dde0(WasmMemoryObject::array_buffer(memory_object.op_arrow()), &raw mut shared_ab)
                && !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                    shared_ab.op_arrow(),
                ))
            {
                // Clear the JSArrayBuffer such that we allocate a fresh one on the next
                // access. Check that the stored backing store is correct, because that
                // will be used to create the new JSArrayBuffer.
                // Only refresh array buffers whose associated Wasm memory actually grew.
                if JSArrayBuffer::byte_length(shared_ab.op_arrow())
                    < BackingStore::byte_length(
                        CppGCManaged_Ptr::<BackingStore>::op_arrow(
                            &mut rt::scoped(WasmMemoryObject::backing_store(memory_object.op_arrow())).0,
                        ),
                        memory_order_relaxed,
                    )
                {
                    WasmMemoryObject::set_array_buffer(
                        memory_object.op_arrow(),
                        Tagged_Union_JSArrayBuffer_Undefined::internal_new_T_674_75701::<Undefined>(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }
}

/// Whether this is Wasm memory, and if 32 or 64 bit.
pub type WasmMemoryFlag = u8;
pub mod wasm_memory_flag {
    pub const kNotWasm: u8 = 0;
    pub const kWasmMemory32: u8 = 1;
    pub const kWasmMemory64: u8 = 2;
}

/// Whether a grow operation specifies a delta or a target size.
pub type GrowMode = u8;
pub mod grow_mode {
    pub const kGrowBy: u8 = 0;
    pub const kGrowTo: u8 = 1;
}

/// The {BackingStore} data structure stores all the low-level details about the
/// backing store of an array buffer or Wasm memory, including its base address
/// and length, whether it is shared, provided by the embedder, has guard
/// regions, etc. Instances of this classes *own* the underlying memory
/// when they are created through one of the {Allocate()} methods below,
/// and the destructor frees the memory (and page allocation if necessary).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore {
    pub buffer_start_: *mut rt::c_void,
    pub byte_length_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Max byte length of the corresponding JSArrayBuffer(s).
    pub max_byte_length_: usize,
    /// Amount of the memory allocated
    pub byte_capacity_: usize,
    /// Unique ID of this backing store. Currently only used by DevTools, to
    /// identify stores used by several ArrayBuffers or WebAssembly memories
    /// (reported by the inspector as [[ArrayBufferData]] internal property)
    pub id_: u32,
    pub page_allocator_: weak_ptr<PageAllocator>,
    pub type_specific_data_: BackingStore_TypeSpecificData,
    pub flags_: atomic_EnumSet_Flag_u16,
}

impl BackingStore {
    pub const kTypeID: ManagedTypeId = managed_type_id::kBackingStore;

    /// Accessors.
    /// Internally, we treat nullptr as the empty buffer value. However,
    /// externally, we should use the EmptyBackingStoreBuffer() constant for that
    /// purpose as the buffer pointer should always point into the sandbox. As
    /// such, this is the place where we convert between these two.
    #[inline]
    pub unsafe fn buffer_start(this: *const Self) -> *mut rt::c_void {
        if !(*this).buffer_start_.is_null() { (*this).buffer_start_ } else { EmptyBackingStoreBuffer() }
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self, memory_order: memory_order) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).byte_length_.base.base,
            memory_order,
        )
    }

    /// Returns the address of the atomic byte length. Used by WebAssembly shared
    /// memories to observe dynamic growth directly from JIT code without writing
    /// to trusted space.
    #[inline]
    pub unsafe fn byte_length_address(
        this: *const Self,
    ) -> *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>> {
        &raw const (*this).byte_length_
    }

    #[inline]
    pub unsafe fn max_byte_length(this: *const Self) -> usize { (*this).max_byte_length_ }

    #[inline]
    pub unsafe fn byte_capacity(this: *const Self) -> usize { (*this).byte_capacity_ }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> StrongAlias<SharedFlagTag, bool> {
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(Self::has_flag(this, Self::kIsShared))
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> StrongAlias<ResizableFlagTag, bool> {
        StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(Self::has_flag(this, Self::kIsResizableByJs))
    }

    #[inline]
    pub unsafe fn is_immutable(this: *const Self) -> StrongAlias<ImmutableFlagTag, bool> {
        StrongAlias::<ImmutableFlagTag, bool>::base_new_T_68e01(Self::has_flag(this, Self::kIsImmutable))
    }

    #[inline]
    pub unsafe fn is_wasm_memory(this: *const Self) -> bool { Self::has_flag(this, Self::kIsWasmMemory) }

    #[inline]
    pub unsafe fn is_wasm_memory64(this: *const Self) -> bool { Self::has_flag(this, Self::kIsWasmMemory64) }

    #[inline]
    pub unsafe fn wasm_memory_flag(this: *const Self) -> WasmMemoryFlag {
        if Self::is_wasm_memory64(this) {
            return wasm_memory_flag::kWasmMemory64;
        }
        if Self::is_wasm_memory(this) {
            return wasm_memory_flag::kWasmMemory32;
        }
        wasm_memory_flag::kNotWasm
    }

    #[inline]
    pub unsafe fn has_guard_regions(this: *const Self) -> StrongAlias<HasGuardRegionsTag, bool> {
        StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(Self::has_flag(this, Self::kHasGuardRegions))
    }

    #[inline]
    pub unsafe fn set_is_immutable(this: *mut Self, immutable: bool) {
        if immutable {
            Self::set_flag(this, Self::kIsImmutable);
        } else {
            Self::clear_flag(this, Self::kIsImmutable);
        }
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { (*this).byte_capacity_ == 0 }
}

pub type BackingStore_ResizeOrGrowResult = u32;
impl BackingStore {
    pub const kSuccess: BackingStore_ResizeOrGrowResult = 0;
    pub const kFailure: BackingStore_ResizeOrGrowResult = 1;
    pub const kRace: BackingStore_ResizeOrGrowResult = 2;

    /// Returns the size of the external memory owned by this backing store.
    /// It is used for triggering GCs based on the external memory pressure.
    #[inline]
    pub unsafe fn PerIsolateAccountingLength(this: *mut Self) -> usize {
        // TODO(titzer): SharedArrayBuffers and shared WasmMemorys cause problems
        // with accounting for per-isolate external memory. In particular, sharing
        // the same array buffer or memory multiple times, which happens in stress
        // tests, can cause overcounting, leading to GC thrashing. Fix with global
        // accounting?
        if Self::has_flag(this, Self::kIsShared) {
            return 0;
        }
        // Wasm backing stores are already accounted for via the
        // `Managed<BackingStore>` stored in the `WasmMemoryObject`. The latter is
        // referenced from the `JSArrayBuffer` via the
        // `array_buffer_wasm_memory_symbol`. (There's a IfChange -> ThenChange lint
        // check in place for this.)
        if Self::is_wasm_memory(this) {
            return 0;
        }
        // Check if the backing store has an empty deleter. Even if the backing
        // store is freed after GC, it would not free the memory block.
        if Self::has_flag(this, Self::kEmptyDeleter) {
            return 0;
        }
        Self::byte_length(this, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }
}

pub type BackingStore_Flag = u32;
impl BackingStore {
    pub const kIsShared: BackingStore_Flag = 0;
    pub const kIsResizableByJs: BackingStore_Flag = 1;
    pub const kIsImmutable: BackingStore_Flag = 2;
    pub const kIsWasmMemory: BackingStore_Flag = 3;
    pub const kIsWasmMemory64: BackingStore_Flag = 4;
    pub const kHoldsSharedPtrToAllocater: BackingStore_Flag = 5;
    pub const kHasGuardRegions: BackingStore_Flag = 6;
    pub const kGloballyRegistered: BackingStore_Flag = 7;
    pub const kCustomDeleter: BackingStore_Flag = 8;
    pub const kEmptyDeleter: BackingStore_Flag = 9;

    #[inline]
    pub unsafe fn has_flag(this: *const Self, flag: BackingStore_Flag) -> bool {
        __atomic_base_EnumSet_Flag_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        )
        .base_contains_Flag_const_df8b4(flag)
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, flag: BackingStore_Flag) {
        let mut old_flags = __atomic_base_EnumSet_Flag_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        );
        while !__atomic_base_EnumSet_Flag_u16_0::compare_exchange_weak(
            &raw mut (*this).flags_.base,
            &raw mut old_flags,
            old_flags.base_op_or_Flag_const_1aac5(flag),
            memory_order_relaxed,
        ) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn clear_flag(this: *mut Self, flag: BackingStore_Flag) {
        let mut old_flags = __atomic_base_EnumSet_Flag_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        );
        while !__atomic_base_EnumSet_Flag_u16_0::compare_exchange_weak(
            &raw mut (*this).flags_.base,
            &raw mut old_flags,
            old_flags.op_sub(flag),
            memory_order_relaxed,
        ) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn holds_shared_ptr_to_allocator(this: *const Self) -> bool {
        Self::has_flag(this, Self::kHoldsSharedPtrToAllocater)
    }

    #[inline]
    pub unsafe fn custom_deleter(this: *const Self) -> bool { Self::has_flag(this, Self::kCustomDeleter) }

    #[inline]
    pub unsafe fn globally_registered(this: *const Self) -> bool { Self::has_flag(this, Self::kGloballyRegistered) }

    #[inline]
    pub unsafe fn set_page_allocator(this: *mut Self, mut page_allocator: weak_ptr<PageAllocator>) {
        let _page_allocator = rt::guard(&raw mut page_allocator);
        weak_ptr::<PageAllocator>::op_assign(&raw mut (*this).page_allocator_, &raw mut page_allocator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_TypeSpecificData {
    /// Holds a shared_ptr to the ArrayBuffer::Allocator instance, if requested
    /// so by the embedder through setting
    /// Isolate::CreateParams::array_buffer_allocator_shared.
    pub v8_api_array_buffer_allocator_shared: shared_ptr<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>,
}

impl BackingStore_TypeSpecificData {
    /// If this backing store was allocated through the ArrayBufferAllocator API,
    /// this is a direct pointer to the API object for freeing the backing
    /// store.
    #[inline(always)]
    pub unsafe fn v8_api_array_buffer_allocator(&self) -> *mut *mut ArrayBuffer_Allocator {
        &raw const *self as *mut *mut ArrayBuffer_Allocator
    }

    /// For shared Wasm memories, this is a list of all the attached memory
    /// objects, which is needed to grow shared backing stores.
    #[inline(always)]
    pub unsafe fn shared_wasm_memory_data(&self) -> *mut *mut SharedWasmMemoryData {
        &raw const *self as *mut *mut SharedWasmMemoryData
    }

    /// Custom deleter for the backing stores that wrap memory blocks that are
    /// allocated with a custom allocator.
    #[inline(always)]
    pub unsafe fn deleter(&self) -> *mut BackingStore_TypeSpecificData_DeleterInfo {
        &raw const *self as *mut BackingStore_TypeSpecificData_DeleterInfo
    }
}

impl BackingStore_TypeSpecificData {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            v8_api_array_buffer_allocator_shared: rt::room!(shared_ptr<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>),
        };
        *this.v8_api_array_buffer_allocator() = std::ptr::null_mut::<ArrayBuffer_Allocator>();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Custom deleter for the backing stores that wrap memory blocks that are
/// allocated with a custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore_TypeSpecificData_DeleterInfo {
    pub callback: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

/// A global, per-process mapping from buffer addresses to backing stores
/// of wasm memory objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalBackingStoreRegistry {
    pub _empty: u8,
}
