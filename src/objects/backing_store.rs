// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/backing-store.cc, src/objects/backing-store.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_array_buffer;
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_internal::{GB, MB, ManagedTypeId};
use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::unordered_map;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::atomic::{
    AtomicBackingStoreFlag, AtomicBaseBackingStoreFlag, AtomicBasePerThreadSynchState, AtomicBaseTrue, AtomicBaseUsize,
    AtomicU32, AtomicUsize, CxxAtomicImplPerThreadSynchState, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST,
    __cxx_atomic_base_impl, memory_order,
};
use crate::lib::functional::function_3;
use crate::lib::hash_table::HashIteratorVoidPtrHashValueTypeHashNodePtr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{UniquePtrBackingStore_2, shared_ptr, weak_ptr};
use crate::lib::optional::{OptionalMutexGuard, optional};
use crate::lib::unordered_map::{UnorderedMapBackingStore, __hash_map_iterator};
use crate::lib::utility::PairVoidPtrConstBackingStore;
use crate::lib::vector::{VectorBackingStore_2, VectorIsolate_2};
use crate::opaque::{
    CustomDeleterTag, EmptyDeleterTag, HasGuardRegionsTag, HeapObjectSizeTag, ImmutableFlagTag, InitializedFlagTag,
    ResizableFlagTag, SharedFlagTag,
};
use crate::src::api::api;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::functional::function_ref;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{
    check, check_2, check_implies, check_not_null, check_with_msg, cmp_le_impl_usize, v8_fatal,
};
use crate::src::base::platform::mutex::{Construct, LockGuard, Mutex};
use crate::src::base::strong_alias::{StrongAlias, eq};
use crate::src::common::globals::{AllocationType, GarbageCollectionReason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{cast, try_cast_tagged_union};
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::{CastTraitsJSArrayBuffer, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSArrayBuffer, TaggedObject};
use crate::src::objects::union::Union;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::sandbox::{Sandbox, empty_backing_store_buffer};
use crate::src::trap_handler::handler_outside::{register_covered_memory, unregister_covered_memory};
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::allocation::{
    allocate_page_size, allocate_pages, free_pages, get_platform_page_allocator, set_permissions_void,
};
use crate::src::utils::utils::{print_f, round_up_to_page_size};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::WasmEngine;
use crate::src::wasm::wasm_limits::MAX_MEMORY64_SIZE;
use crate::src::wasm::wasm_objects::WasmMemoryObject;

/// Whether this is Wasm memory, and if 32 or 64 bit.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmMemoryFlag {
    NotWasm,
    WasmMemory32,
    WasmMemory64,
}

/// Whether a grow operation specifies a delta or a target size.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GrowMode {
    GrowBy,
    GrowTo,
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
    pub buffer_start: *mut rt::c_void,
    pub byte_length: AtomicUsize,
    /// Max byte length of the corresponding JSArrayBuffer(s).
    pub max_byte_length: usize,
    /// Amount of the memory allocated
    pub byte_capacity: usize,
    /// Unique ID of this backing store. Currently only used by DevTools, to
    /// identify stores used by several ArrayBuffers or WebAssembly memories
    /// (reported by the inspector as [[ArrayBufferData]] internal property)
    pub id: u32,
    pub page_allocator: weak_ptr<PageAllocator>,
    pub type_specific_data: TypeSpecificData,
    pub flags: AtomicBackingStoreFlag,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResizeOrGrowResult {
    Success,
    Failure,
    Race,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackingStoreFlag {
    IsShared,
    IsResizableByJs,
    IsImmutable,
    IsWasmMemory,
    IsWasmMemory64,
    HoldsSharedPtrToAllocater,
    HasGuardRegions,
    GloballyRegistered,
    CustomDeleter,
    EmptyDeleter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeSpecificData {
    /// Holds a shared_ptr to the ArrayBuffer::Allocator instance, if requested
    /// so by the embedder through setting
    /// Isolate::CreateParams::array_buffer_allocator_shared.
    pub v8_api_array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
}

impl TypeSpecificData {
    /// If this backing store was allocated through the ArrayBufferAllocator API,
    /// this is a direct pointer to the API object for freeing the backing
    /// store.
    #[inline(always)]
    pub unsafe fn v8_api_array_buffer_allocator(&self) -> *mut *mut ArrayBufferAllocator {
        &raw const self.v8_api_array_buffer_allocator_shared as *mut *mut ArrayBufferAllocator
    }

    /// For shared Wasm memories, this is a list of all the attached memory
    /// objects, which is needed to grow shared backing stores.
    #[inline(always)]
    pub unsafe fn shared_wasm_memory_data(&self) -> *mut *mut SharedWasmMemoryData {
        &raw const self.v8_api_array_buffer_allocator_shared as *mut *mut SharedWasmMemoryData
    }

    /// Custom deleter for the backing stores that wrap memory blocks that are
    /// allocated with a custom allocator.
    #[inline(always)]
    pub unsafe fn deleter(&self) -> *mut DeleterInfo {
        &raw const self.v8_api_array_buffer_allocator_shared as *mut DeleterInfo
    }
}

/// Custom deleter for the backing stores that wrap memory blocks that are
/// allocated with a custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleterInfo {
    pub callback: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl TypeSpecificData {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { v8_api_array_buffer_allocator_shared: rt::room!(shared_ptr<ArrayBufferAllocator>) };
        *this.v8_api_array_buffer_allocator() = std::ptr::null_mut::<ArrayBufferAllocator>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl BackingStore {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::BackingStore;

    /// Accessors.
    /// Internally, we treat nullptr as the empty buffer value. However,
    /// externally, we should use the empty_backing_store_buffer() constant for that
    /// purpose as the buffer pointer should always point into the sandbox. As
    /// such, this is the place where we convert between these two.
    #[inline]
    pub unsafe fn buffer_start(this: *const Self) -> *mut rt::c_void {
        if !(*this).buffer_start.is_null() { (*this).buffer_start } else { empty_backing_store_buffer() }
    }

    #[inline]
    pub unsafe fn byte_length(this: *const Self, memory_order: memory_order) -> usize {
        AtomicBaseUsize::load(&raw const (*this).byte_length.base.base, memory_order)
    }

    /// Returns the address of the atomic byte length. Used by WebAssembly shared
    /// memories to observe dynamic growth directly from JIT code without writing
    /// to trusted space.
    #[inline]
    pub unsafe fn byte_length_address(this: *const Self) -> *const AtomicUsize { &raw const (*this).byte_length }

    #[inline]
    pub unsafe fn max_byte_length(this: *const Self) -> usize { (*this).max_byte_length }

    #[inline]
    pub unsafe fn byte_capacity(this: *const Self) -> usize { (*this).byte_capacity }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> StrongAlias<SharedFlagTag, bool> {
        StrongAlias::<SharedFlagTag, bool>::from_move(Self::has_flag(this, BackingStoreFlag::IsShared))
    }

    #[inline]
    pub unsafe fn is_resizable_by_js(this: *const Self) -> StrongAlias<ResizableFlagTag, bool> {
        StrongAlias::<ResizableFlagTag, bool>::from_move(Self::has_flag(this, BackingStoreFlag::IsResizableByJs))
    }

    #[inline]
    pub unsafe fn is_immutable(this: *const Self) -> StrongAlias<ImmutableFlagTag, bool> {
        StrongAlias::<ImmutableFlagTag, bool>::from_move(Self::has_flag(this, BackingStoreFlag::IsImmutable))
    }

    #[inline]
    pub unsafe fn is_wasm_memory(this: *const Self) -> bool { Self::has_flag(this, BackingStoreFlag::IsWasmMemory) }

    #[inline]
    pub unsafe fn is_wasm_memory64(this: *const Self) -> bool { Self::has_flag(this, BackingStoreFlag::IsWasmMemory64) }

    #[inline]
    pub unsafe fn wasm_memory_flag(this: *const Self) -> WasmMemoryFlag {
        if Self::is_wasm_memory64(this) {
            return WasmMemoryFlag::WasmMemory64;
        }
        if Self::is_wasm_memory(this) {
            return WasmMemoryFlag::WasmMemory32;
        }
        WasmMemoryFlag::NotWasm
    }

    #[inline]
    pub unsafe fn has_guard_regions(this: *const Self) -> StrongAlias<HasGuardRegionsTag, bool> {
        StrongAlias::<HasGuardRegionsTag, bool>::from_move(Self::has_flag(this, BackingStoreFlag::HasGuardRegions))
    }

    #[inline]
    pub unsafe fn set_is_immutable(this: *mut Self, immutable: bool) {
        if immutable {
            Self::set_flag(this, BackingStoreFlag::IsImmutable);
        } else {
            Self::clear_flag(this, BackingStoreFlag::IsImmutable);
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).byte_capacity == 0 }

    /// Returns the size of the external memory owned by this backing store.
    /// It is used for triggering GCs based on the external memory pressure.
    #[inline]
    pub unsafe fn per_isolate_accounting_length(this: *mut Self) -> usize {
        // TODO(titzer): SharedArrayBuffers and shared WasmMemorys cause problems
        // with accounting for per-isolate external memory. In particular, sharing
        // the same array buffer or memory multiple times, which happens in stress
        // tests, can cause overcounting, leading to GC thrashing. Fix with global
        // accounting?
        if Self::has_flag(this, BackingStoreFlag::IsShared) {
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
        if Self::has_flag(this, BackingStoreFlag::EmptyDeleter) {
            return 0;
        }
        Self::byte_length(this, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn has_flag(this: *const Self, flag: BackingStoreFlag) -> bool {
        AtomicBaseBackingStoreFlag::load(&raw const (*this).flags.base, MEMORY_ORDER_RELAXED)
            .contains_backing_store_flag(flag)
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, flag: BackingStoreFlag) {
        let mut old_flags = AtomicBaseBackingStoreFlag::load(&raw const (*this).flags.base, MEMORY_ORDER_RELAXED);
        while !AtomicBaseBackingStoreFlag::compare_exchange_weak(
            &raw mut (*this).flags.base,
            &raw mut old_flags,
            old_flags.bitor_2(flag),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn clear_flag(this: *mut Self, flag: BackingStoreFlag) {
        let mut old_flags = AtomicBaseBackingStoreFlag::load(&raw const (*this).flags.base, MEMORY_ORDER_RELAXED);
        while !AtomicBaseBackingStoreFlag::compare_exchange_weak(
            &raw mut (*this).flags.base,
            &raw mut old_flags,
            old_flags.sub_backing_store_flag(flag),
            MEMORY_ORDER_RELAXED,
        ) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn holds_shared_ptr_to_allocator(this: *const Self) -> bool {
        Self::has_flag(this, BackingStoreFlag::HoldsSharedPtrToAllocater)
    }

    #[inline]
    pub unsafe fn custom_deleter(this: *const Self) -> bool { Self::has_flag(this, BackingStoreFlag::CustomDeleter) }

    #[inline]
    pub unsafe fn globally_registered(this: *const Self) -> bool {
        Self::has_flag(this, BackingStoreFlag::GloballyRegistered)
    }

    #[inline]
    pub unsafe fn set_page_allocator(this: *mut Self, mut page_allocator: weak_ptr<PageAllocator>) {
        let _page_allocator = rt::guard(&raw mut page_allocator);
        weak_ptr::<PageAllocator>::assign_move(&raw mut (*this).page_allocator, &raw mut page_allocator);
    }
}

/// A global, per-process mapping from buffer addresses to backing stores
/// of wasm memory objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalBackingStoreRegistry {
    pub _empty: u8,
}

pub const FULL_GUARD_SIZE32: usize = 8 * GB as usize;

pub static NEXT_BACKING_STORE_ID: rt::Global<AtomicU32> = rt::Global::new(AtomicU32 {
    base: AtomicBaseTrue::<u32> {
        base: AtomicBasePerThreadSynchState {
            __a: CxxAtomicImplPerThreadSynchState {
                base: __cxx_atomic_base_impl::<u32> { __a_value: 1 },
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
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationStatus {
    /// Succeeded on the first try
    Success,
    /// Succeeded after garbage collection
    SuccessAfterRetry,
    /// Failed because Wasm is at its address
    /// space limit
    AddressSpaceLimitReachedFailure,
    /// Failed for an unknown reason
    OtherFailure,
}

pub unsafe fn get_reserved_region(
    has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
    wasm_memory: WasmMemoryFlag,
    buffer_start: *mut rt::c_void,
    byte_capacity: usize,
) -> AddressRegion {
    AddressRegion::with_address(
        buffer_start as usize,
        BackingStore::get_wasm_reservation_size(has_guard_regions, byte_capacity, wasm_memory),
    )
}

pub unsafe fn record_status(isolate: *mut Isolate, status: AllocationStatus) {
    Histogram::add_sample(Counters::wasm_memory_allocation_result(Isolate::counters(isolate)), status as i32);
}

impl BackingStore {
    /// Return the size of the reservation needed for a wasm backing store.
    pub unsafe fn get_wasm_reservation_size(
        has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
        byte_capacity: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> usize {
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool(&raw const has_guard_regions) {
            if is_wasm_memory64 {
                return MAX_MEMORY64_SIZE;
            } else {
                const { assert!(FULL_GUARD_SIZE32 >= 4 * GB as usize) };
                return FULL_GUARD_SIZE32;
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
    pub grow_mutex: Mutex,
    pub isolates: VectorIsolate_2,
}

impl SharedWasmMemoryData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).grow_mutex);
        (*this).isolates = VectorIsolate_2::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorIsolate_2::destroy(&raw mut (*this).isolates);
        Mutex::destroy(&raw mut (*this).grow_mutex);
    }
}

impl BackingStore {
    pub unsafe fn construct(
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
        (*this).buffer_start = buffer_start;
        (*this).byte_length = AtomicUsize::from_d(byte_length);
        (*this).max_byte_length = max_byte_length;
        (*this).byte_capacity = byte_capacity;
        (*this).id = AtomicBaseTrue::<u32>::fetch_add(
            NEXT_BACKING_STORE_ID.p() as *mut AtomicBaseTrue<u32>,
            1,
            MEMORY_ORDER_SEQ_CST,
        );
        (*this).page_allocator = weak_ptr::<PageAllocator>::new();
        (*this).type_specific_data = TypeSpecificData::new();
        (*this).flags = AtomicBackingStoreFlag::new();
        let is_wasm_memory = !matches!(wasm_memory, WasmMemoryFlag::NotWasm);
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        // TODO(v8:11111): RAB / GSAB - Wasm integration.
        // TODO(1445003): Demote to a DCHECK once we found the issue.
        // Wasm memory should never be empty (== zero capacity). Otherwise
        // {JSArrayBuffer::Attach} would replace it by the {empty_backing_store} and we
        // loose information.
        // This is particularly important for shared Wasm memory.
        check_implies!(is_wasm_memory, byte_capacity != 0, c"is_wasm_memory implies byte_capacity != 0");
        let mut flags = EnumSet::<BackingStoreFlag, u16>::new_backing_store_flag();
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const shared) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::IsShared);
        }
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const resizable) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::IsResizableByJs);
        }
        if *StrongAlias::<ImmutableFlagTag, bool>::to_bool(&raw const immutable) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::IsImmutable);
        }
        if is_wasm_memory {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::IsWasmMemory);
        }
        if is_wasm_memory64 {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::IsWasmMemory64);
        }
        if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool(&raw const has_guard_regions) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::HasGuardRegions);
        }
        if *StrongAlias::<CustomDeleterTag, bool>::to_bool(&raw const custom_deleter) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::CustomDeleter);
        }
        if *StrongAlias::<EmptyDeleterTag, bool>::to_bool(&raw const empty_deleter) {
            EnumSet::<BackingStoreFlag, u16>::add_backing_store_flag(&raw mut flags, BackingStoreFlag::EmptyDeleter);
        }
        AtomicBaseBackingStoreFlag::store(&raw mut (*this).flags.base, flags, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            GlobalBackingStoreRegistry::unregister(this);
            let _clear_shared_allocator = rt::scoped(ClearSharedAllocator { bs: this });
            if (*this).buffer_start.is_null() {
                break 'body;
            }
            let free_resizable_memory = BackingStoreClosure { this_: this };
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
                if *StrongAlias::<HasGuardRegionsTag, bool>::to_bool(&Self::has_guard_regions(this)) {
                    unregister_covered_memory((*this).buffer_start as usize, reservation_size);
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&Self::is_shared(this)) {
                    // Deallocate the list of attached memory objects.
                    let shared_data = Self::get_shared_wasm_memory_data(this);
                    if !shared_data.is_null() {
                        SharedWasmMemoryData::destroy(shared_data);
                        rt::operator_delete(shared_data as *mut rt::c_void);
                    }
                }
                // Wasm memories are always allocated through the page allocator.
                BackingStoreClosure::call(&raw const free_resizable_memory);
                break 'body;
            }
            if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&Self::is_resizable_by_js(this)) {
                BackingStoreClosure::call(&raw const free_resizable_memory);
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
                    AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base),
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
                AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base),
            );
        }
        TypeSpecificData::destroy(&raw mut (*this).type_specific_data);
        weak_ptr::<PageAllocator>::destroy(&raw mut (*this).page_allocator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for BackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BackingStore::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearSharedAllocator {
    pub bs: *mut BackingStore,
}

impl ClearSharedAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !BackingStore::holds_shared_ptr_to_allocator((*this).bs) {
            return;
        }
        <shared_ptr<ArrayBufferAllocator>>::destroy(
            &raw mut (*(*this).bs).type_specific_data.v8_api_array_buffer_allocator_shared,
        );
    }
}

impl rt::Destroy for ClearSharedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearSharedAllocator) { ClearSharedAllocator::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreClosure {
    pub this_: *mut BackingStore,
}

impl BackingStoreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let region = get_reserved_region(
            BackingStore::has_guard_regions((*this).this_),
            BackingStore::wasm_memory_flag((*this).this_),
            (*(*this).this_).buffer_start,
            (*(*this).this_).byte_capacity,
        );
        if !region.is_empty() && !(*(*this).this_).page_allocator.expired() {
            rt::scoped!(
                shared_ptr<PageAllocator>,
                page_allocator = weak_ptr::<PageAllocator>::lock(&raw const (*(*this).this_).page_allocator)
            );
            free_pages(page_allocator.get(), region.begin() as *mut rt::c_void, region.size());
        }
    }
}

impl BackingStore {
    /// Allocate an array buffer backing store using the default method,
    /// which currently is the embedder-provided array buffer allocator.
    /// Allocate a backing store using the array buffer allocator from the embedder.
    pub unsafe fn allocate(
        isolate: *mut Isolate,
        byte_length: usize,
        shared: StrongAlias<SharedFlagTag, bool>,
        initialized: StrongAlias<InitializedFlagTag, bool>,
    ) -> UniquePtrBackingStore_2 {
        let mut buffer_start: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let allocator = Isolate::array_buffer_allocator(isolate);
        check_not_null!(allocator, c"(allocator) != nullptr");
        if byte_length > ((**(allocator as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(allocator) {
            return UniquePtrBackingStore_2::new();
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
                    Isolate::heap(isolate),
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
                return UniquePtrBackingStore_2::new();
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
            StrongAlias::<ResizableFlagTag, bool>::from_move(false),
            StrongAlias::<ImmutableFlagTag, bool>::from_move(false),
            WasmMemoryFlag::NotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::from_move(false),
            StrongAlias::<CustomDeleterTag, bool>::from_move(false),
            StrongAlias::<EmptyDeleterTag, bool>::from_move(false),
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
        UniquePtrBackingStore_2::with_p(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateClosure {
    pub allocator: *mut ArrayBufferAllocator,
    pub initialized: StrongAlias<InitializedFlagTag, bool>,
}

impl AllocateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_length: usize) -> *mut rt::c_void {
        if !*StrongAlias::<InitializedFlagTag, bool>::to_bool(&raw const (*this).initialized) {
            return ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate_uninitialized)(
                (*this).allocator,
                byte_length,
            );
        }
        ((**((*this).allocator as *const *const ArrayBufferAllocatorVtable)).allocate)((*this).allocator, byte_length)
    }
}

impl Call<usize, *mut rt::c_void, 0, (), 0> for AllocateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, byte_length: usize) -> *mut rt::c_void {
        AllocateClosure::call(this, byte_length)
    }
}

impl BackingStore {
    pub unsafe fn set_allocator_from_isolate(this: *mut Self, isolate: *mut Isolate) {
        {
            rt::scoped!(
                shared_ptr<ArrayBufferAllocator>,
                allocator_shared = Isolate::array_buffer_allocator_shared(isolate)
            );
            if allocator_shared.to_bool() {
                Self::set_flag(this, BackingStoreFlag::HoldsSharedPtrToAllocater);
                rt::new_at(
                    &raw mut (*this).type_specific_data.v8_api_array_buffer_allocator_shared,
                    <shared_ptr<ArrayBufferAllocator>>::new_move(&raw mut allocator_shared),
                );
            } else {
                *(*this).type_specific_data.v8_api_array_buffer_allocator() = Isolate::array_buffer_allocator(isolate);
            }
        }
    }

    /// Tries to allocate `maximum_pages` of memory and commit `initial_pages`.
    ///
    /// If {isolate} is not null, initial failure to allocate the backing store may
    /// trigger GC, after which the allocation is retried. If {isolate} is null, no
    /// GC will be triggered.
    pub unsafe fn try_allocate_and_partially_commit_memory(
        mut isolate: *mut Isolate,
        byte_length: usize,
        max_byte_length: usize,
        mut page_size: usize,
        initial_pages: usize,
        mut maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: StrongAlias<SharedFlagTag, bool>,
        has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
    ) -> UniquePtrBackingStore_2 {
        // Enforce engine limitation on the maximum number of pages.
        if maximum_pages > rt::div(usize::MAX, page_size) {
            return UniquePtrBackingStore_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Cannot reserve 0 pages on some OSes.
        if maximum_pages == 0 {
            maximum_pages = 1;
        }
        if FlagValues::TRACE_BACKING_STORE.to_bool() {
            print_f(c"BSw:try   %zu pages, %zu max\n".as_ptr(), rt::va!(initial_pages, maximum_pages));
        }
        let is_wasm_memory = !matches!(wasm_memory, WasmMemoryFlag::NotWasm);
        // For accounting purposes, whether a GC was necessary.
        let mut did_retry = false;
        let gc_retry = BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 {
            isolate: &raw mut isolate,
            did_retry: &raw mut did_retry,
        };
        let byte_capacity = maximum_pages.wrapping_mul(page_size);
        let mut reservation_size = Self::get_wasm_reservation_size(has_guard_regions, byte_capacity, wasm_memory);
        // --------------------------------------------------------------------------
        // Allocate pages (inaccessible by default).
        // --------------------------------------------------------------------------
        let mut allocation_base: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let group: *mut IsolateGroup =
            if !isolate.is_null() { Isolate::isolate_group(isolate) } else { IsolateGroup::current() };
        rt::scoped!(
            shared_ptr<PageAllocator>,
            page_allocator_shared_ptr =
                weak_ptr::<PageAllocator>::lock(&rt::scoped(IsolateGroup::get_backing_store_page_allocator(group)).0)
        );
        let mut page_allocator = page_allocator_shared_ptr.get();
        let allocate_pages = BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
            allocation_base: &raw mut allocation_base,
            page_allocator: &raw mut page_allocator,
            reservation_size: &raw mut reservation_size,
            page_size: &raw mut page_size,
        };
        if !BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3::call::<
            BackingStoreTryAllocateAndPartiallyCommitMemoryClosure,
        >(&raw const gc_retry, &raw const allocate_pages)
        {
            // Page allocator could not reserve enough pages.
            if !isolate.is_null() {
                record_status(isolate, AllocationStatus::OtherFailure);
            }
            if FlagValues::TRACE_BACKING_STORE.to_bool() {
                print_f(c"BSw:try   failed to allocate pages\n".as_ptr(), rt::va!());
            }
            return UniquePtrBackingStore_2::new();
        }
        let mut buffer_start = allocation_base as *mut u8;
        // --------------------------------------------------------------------------
        // Commit the initial pages (allow read/write).
        // --------------------------------------------------------------------------
        let mut committed_byte_length = initial_pages.wrapping_mul(page_size);
        let commit_memory = BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
            committed_byte_length: &raw mut committed_byte_length,
            page_allocator: &raw mut page_allocator,
            buffer_start: &raw mut buffer_start,
        };
        if !BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3::call::<
            BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
        >(&raw const gc_retry, &raw const commit_memory)
        {
            if FlagValues::TRACE_BACKING_STORE.to_bool() {
                print_f(
                    c"BSw:try   failed to set permissions (%p, %zu)\n".as_ptr(),
                    rt::va!(buffer_start, committed_byte_length),
                );
            }
            free_pages(page_allocator, allocation_base, reservation_size);
            // set_permissions put us over the process memory limit.
            // We return an empty result so that the caller can throw an exception.
            return UniquePtrBackingStore_2::new();
        }
        if !isolate.is_null() {
            record_status(
                isolate,
                if did_retry { AllocationStatus::SuccessAfterRetry } else { AllocationStatus::Success },
            );
        }
        let resizable: StrongAlias<ResizableFlagTag, bool> = if is_wasm_memory {
            StrongAlias::<ResizableFlagTag, bool>::from_move(false)
        } else {
            StrongAlias::<ResizableFlagTag, bool>::from_move(true)
        };
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            result,
            buffer_start as *mut rt::c_void,
            byte_length,
            max_byte_length,
            byte_capacity,
            shared,
            resizable,
            StrongAlias::<ImmutableFlagTag, bool>::from_move(false),
            wasm_memory,
            has_guard_regions,
            StrongAlias::<CustomDeleterTag, bool>::from_move(false),
            StrongAlias::<EmptyDeleterTag, bool>::from_move(false),
        );
        if page_allocator_shared_ptr.to_bool() {
            Self::set_page_allocator(result, weak_ptr::<PageAllocator>::from_shared_ptr(page_allocator_shared_ptr));
        }
        if FlagValues::TRACE_BACKING_STORE.to_bool() {
            print_f(
                c"BSw:alloc bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), byte_length, byte_capacity, reservation_size),
            );
        }
        UniquePtrBackingStore_2::with_p(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 {
    pub isolate: *mut *mut Isolate,
    /// Collect garbage and retry.
    pub did_retry: *mut bool,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 {
    #[inline]
    pub unsafe fn call<fn_auto: Copy>(this: *const Self, fn_: *const fn_auto) -> bool
    where
        fn_auto: api::Call<*const fn_auto, bool>,
        FunctionRef<unsafe fn(usize) -> bool>: New<*const fn_auto, *const fn_auto>,
    {
        if <fn_auto as api::Call<*const fn_auto, bool>>::call(fn_) {
            return true;
        }
        if (*(*this).isolate).is_null() {
            return false;
        }
        // Collect garbage and retry.
        *(*this).did_retry = true;
        HeapAllocator::retry_custom_allocate(
            Heap::allocator(Isolate::heap(*(*this).isolate)),
            function_ref::FunctionRef::<unsafe fn(usize) -> bool>::new::<fn_auto>(fn_),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
    pub allocation_base: *mut *mut rt::c_void,
    pub page_allocator: *mut *mut PageAllocator,
    pub reservation_size: *mut usize,
    pub page_size: *mut usize,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        *(*this).allocation_base = allocate_pages(
            *(*this).page_allocator,
            *(*this).reservation_size,
            *(*this).page_size,
            PageAllocatorPermission::NoAccess,
            PageAllocatorAllocationHint::new(),
        );
        !(*(*this).allocation_base).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
    pub committed_byte_length: *mut usize,
    pub page_allocator: *mut *mut PageAllocator,
    pub buffer_start: *mut *mut u8,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        *(*this).committed_byte_length == 0
            || set_permissions_void(
                *(*this).page_allocator,
                *(*this).buffer_start as *mut rt::c_void,
                *(*this).committed_byte_length,
                PageAllocatorPermission::ReadWrite,
            )
    }
}

impl api::Call<*const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, bool>
    for BackingStoreTryAllocateAndPartiallyCommitMemoryClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { BackingStoreTryAllocateAndPartiallyCommitMemoryClosure::call(this) }
}

impl api::Call<*const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2, bool>
    for BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2::call(this) }
}

impl BackingStore {
    /// Allocate the backing store for a Wasm memory.
    /// Allocate a backing store for a Wasm memory. Always use the page allocator
    /// and add guard regions.
    pub unsafe fn allocate_wasm_memory(
        isolate: *mut Isolate,
        initial_pages: usize,
        maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> UniquePtrBackingStore_2 {
        // Wasm pages must be a multiple of the allocation page size.
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        let has_guard_regions = StrongAlias::<HasGuardRegionsTag, bool>::from_move(
            is_trap_handler_enabled()
                && (matches!(wasm_memory, WasmMemoryFlag::WasmMemory32)
                    || (is_wasm_memory64 && (*V8_FLAGS.p()).wasm_memory64_trap_handling.to_bool())),
        );
        let try_allocate = AllocateWasmMemoryClosure { isolate, initial_pages, wasm_memory, shared, has_guard_regions };
        let mut backing_store = AllocateWasmMemoryClosure::call(&raw const try_allocate, maximum_pages);
        let _backing_store = rt::guard(&raw mut backing_store);
        // With guard regions we always reserved a fixed
        // number of pages.
        if !backing_store.to_bool()
            && !*StrongAlias::<HasGuardRegionsTag, bool>::to_bool(&raw const has_guard_regions)
            && maximum_pages.wrapping_sub(initial_pages) >= 4
        {
            // Retry with smaller maximum pages at each retry.
            let delta = maximum_pages.wrapping_sub(initial_pages) / 4;
            let sizes: [usize; 4] = [
                maximum_pages.wrapping_sub(delta),
                maximum_pages.wrapping_sub(2 * delta),
                maximum_pages.wrapping_sub(3 * delta),
                initial_pages,
            ];
            for reduced_maximum_pages in rt::values_in(&raw const sizes) {
                UniquePtrBackingStore_2::assign_move_unique_ptr_move(
                    &raw mut backing_store,
                    &mut rt::scoped(AllocateWasmMemoryClosure::call(&raw const try_allocate, reduced_maximum_pages)).0,
                );
                if backing_store.to_bool() {
                    break;
                }
            }
        }
        if backing_store.to_bool() && *StrongAlias::<HasGuardRegionsTag, bool>::to_bool(&raw const has_guard_regions) {
            let reservation_size = Self::get_wasm_reservation_size(
                Self::has_guard_regions(backing_store.arrow()),
                Self::byte_capacity(backing_store.arrow()),
                Self::wasm_memory_flag(backing_store.arrow()),
            );
            if !register_covered_memory(Self::buffer_start(backing_store.arrow()) as usize, reservation_size) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Failed to register memory with the trap handler".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
        core::mem::forget(_backing_store);
        backing_store
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateWasmMemoryClosure {
    pub isolate: *mut Isolate,
    pub initial_pages: usize,
    pub wasm_memory: WasmMemoryFlag,
    pub shared: StrongAlias<SharedFlagTag, bool>,
    pub has_guard_regions: StrongAlias<HasGuardRegionsTag, bool>,
}

impl AllocateWasmMemoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, maximum_pages: usize) -> UniquePtrBackingStore_2 {
        let mut result = BackingStore::try_allocate_and_partially_commit_memory(
            (*this).isolate,
            (*this).initial_pages.wrapping_mul(WASM_PAGE_SIZE),
            maximum_pages.wrapping_mul(WASM_PAGE_SIZE),
            WASM_PAGE_SIZE,
            (*this).initial_pages,
            maximum_pages,
            (*this).wasm_memory,
            (*this).shared,
            (*this).has_guard_regions,
        );
        let _result = rt::guard(&raw mut result);
        if result.to_bool() && *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*this).shared) {
            let p = rt::operator_new(size_of::<SharedWasmMemoryData>()) as *mut SharedWasmMemoryData;
            *p = rt::zeroed!(SharedWasmMemoryData);
            SharedWasmMemoryData::construct(p);
            *(*result.arrow()).type_specific_data.shared_wasm_memory_data() = p;
        }
        core::mem::forget(_result);
        result
    }
}

impl BackingStore {
    /// Allocate a new, larger, backing store for this Wasm memory and copy the
    /// contents of this backing store into it.
    pub unsafe fn copy_wasm_memory(
        this: *mut Self,
        isolate: *mut Isolate,
        new_pages: usize,
        max_pages: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> UniquePtrBackingStore_2 {
        // Note that we could allocate uninitialized to save initialization cost here,
        // but since Wasm memories are allocated by the page allocator, the zeroing
        // cost is already built-in.
        rt::scoped!(
            UniquePtrBackingStore_2,
            new_backing_store =
                Self::allocate_wasm_memory(isolate, new_pages, max_pages, wasm_memory, Self::is_shared(this))
        );
        if !new_backing_store.to_bool()
            || !eq::<HasGuardRegionsTag>(
                Self::has_guard_regions(new_backing_store.arrow()),
                Self::has_guard_regions(this),
            )
        {
            return UniquePtrBackingStore_2::new();
        }
        if AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base) > 0 {
            // If the allocation was successful, then the new buffer must be at least
            // as big as the old one.
            rt::memcpy(
                Self::buffer_start(new_backing_store.arrow()),
                (*this).buffer_start,
                AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base),
            );
        }
        UniquePtrBackingStore_2::new_move(&raw mut new_backing_store)
    }

    /// Attempt to grow this backing store in place.
    /// Try to grow the size of a wasm memory in place, without realloc + copy.
    /// Returns the previous number of pages on success.
    pub unsafe fn grow_wasm_memory_in_place(
        this: *mut Self,
        isolate: *mut Isolate,
        delta_pages: usize,
        mut max_pages: usize,
        mode: GrowMode,
    ) -> optional<usize> {
        // This function grows wasm memory by
        // * changing the permissions of additional {delta_pages} pages to ReadWrite;
        // * increment {byte_length};
        //
        // Concurrent grows of shared Wasm memory are serialized via {grow_mutex} in
        // {SharedWasmMemoryData}. Without serialization, a racing grow could set
        // {ReadWrite} permissions on pages beyond {byte_length} and then fail if
        // another grow succeeded in between and caused it to exceed {max_pages},
        // leaving out-of-bounds pages accessible to Wasm trap-handler loads/stores
        // and potentially non-zeroed for subsequent grows.
        //
        // The result of this function is the {byte_length} before growing in pages.
        // The result of this function appears like the result of an RMW-update on
        // {byte_length}, i.e. two concurrent calls to this function will result in
        // different return values if {delta_pages} != 0.
        //
        // Invariants:
        // * Permissions are always set incrementally, i.e. for any page {b} with
        //   ReadWrite permission, all pages between the first page {a} and page {b}
        //   also have ReadWrite permission.
        // * {byte_length} is always lower or equal than the amount of memory with
        //   permissions set to ReadWrite;
        //     * This is guaranteed by incrementing {byte_length} after changing the
        //       permissions.
        max_pages = max_pages.min((*this).byte_capacity / WASM_PAGE_SIZE);
        rt::scoped!(OptionalMutexGuard, mutex_guard = OptionalMutexGuard::new());
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&Self::is_shared(this)) {
            OptionalMutexGuard::emplace::<Mutex>(
                &raw mut mutex_guard,
                &mut &raw mut (*Self::get_shared_wasm_memory_data(this)).grow_mutex,
            );
        }
        let old_length = AtomicBaseUsize::load(&raw const (*this).byte_length.base.base, MEMORY_ORDER_SEQ_CST);
        let current_pages = old_length / WASM_PAGE_SIZE;
        // Check if we have exceeded the supplied maximum.
        if matches!(mode, GrowMode::GrowBy) && delta_pages > max_pages.wrapping_sub(current_pages) {
            return optional::<usize>::new_2();
        }
        let new_pages: usize =
            if matches!(mode, GrowMode::GrowTo) { delta_pages } else { current_pages.wrapping_add(delta_pages) };
        if new_pages <= current_pages {
            return optional::from_v_ref(current_pages);
        }
        if new_pages > max_pages {
            return optional::<usize>::new_2();
        }
        let new_length = new_pages.wrapping_mul(WASM_PAGE_SIZE);
        // Try to adjust the permissions on the memory.
        if !set_permissions_void(
            get_platform_page_allocator(),
            (*this).buffer_start,
            new_length,
            PageAllocatorPermission::ReadWrite,
        ) {
            // This is a nondeterministic failure; mark as such in the WasmEngine (for
            // differential fuzzing).
            WasmEngine::set_had_nondeterminism();
            return optional::<usize>::new_2();
        }
        AtomicBaseUsize::store(&raw mut (*this).byte_length.base.base, new_length, MEMORY_ORDER_SEQ_CST);
        optional::from_v_ref(current_pages)
    }

    /// Send asynchronous updates to attached memory objects in other isolates
    /// after the backing store has been grown. Memory objects in this
    /// isolate are updated synchronously.
    pub unsafe fn broadcast_shared_wasm_memory_grow(this: *const Self, isolate: *mut Isolate) {
        GlobalBackingStoreRegistry::broadcast_shared_wasm_memory_grow(isolate, this);
    }

    /// Remove all memory objects in the given isolate that refer to this
    /// backing store.
    pub unsafe fn remove_shared_wasm_memory_objects(isolate: *mut Isolate) {
        GlobalBackingStoreRegistry::purge(isolate);
    }

    /// Update all shared memory objects in this isolate (after a grow operation).
    pub unsafe fn update_shared_wasm_memory_objects(isolate: *mut Isolate) {
        GlobalBackingStoreRegistry::update_shared_wasm_memory_objects(isolate);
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
    pub unsafe fn make_wasm_memory_resizable_by_js(this: *mut Self, resizable: StrongAlias<ResizableFlagTag, bool>) {
        // Shared memory does not update this flag, because different ABs may share
        // the backing store but with different resizability.
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool(&raw const resizable) {
            Self::set_flag(this, BackingStoreFlag::IsResizableByJs);
        } else {
            Self::clear_flag(this, BackingStoreFlag::IsResizableByJs);
        }
    }

    /// Commit already reserved memory (for RAB backing stores (not shared)).
    pub unsafe fn resize_in_place(
        this: *mut Self,
        isolate: *mut Isolate,
        new_byte_length: usize,
    ) -> ResizeOrGrowResult {
        let page_size = allocate_page_size();
        let mut new_committed_pages: usize = 0;
        let mut round_return_value = round_up_to_page_size(
            new_byte_length,
            page_size,
            JSArrayBuffer::MAX_BYTE_LENGTH,
            &raw mut new_committed_pages,
        );
        check!(round_return_value, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        let _cmp = cmp_le_impl_usize(new_byte_length, (*this).max_byte_length);
        rt::check!(_cmp, v8_fatal, c"new_byte_length <= max_byte_length_");
        if new_byte_length < AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base) {
            // Zero the memory so that in case the buffer is grown later, we have
            // zeroed the contents already. This is especially needed for the portion of
            // the memory we're not going to decommit below (since it belongs to a
            // committed page). In addition, we don't rely on all platforms always
            // zeroing decommitted-then-recommitted memory, but zero the memory
            // explicitly here.
            rt::memset(
                ((*this).buffer_start as *mut u8).add(new_byte_length) as *mut rt::c_void,
                0i32,
                AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base).wrapping_sub(new_byte_length),
            );
            // Check if we can un-commit some pages.
            let mut old_committed_pages: usize = 0;
            round_return_value = round_up_to_page_size(
                AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base),
                page_size,
                JSArrayBuffer::MAX_BYTE_LENGTH,
                &raw mut old_committed_pages,
            );
            check!(round_return_value, c"round_return_value");
            if new_committed_pages < old_committed_pages {
                let old_committed_length = old_committed_pages.wrapping_mul(page_size);
                if !set_permissions_void(
                    get_platform_page_allocator(),
                    ((*this).buffer_start as *mut u8).add(new_committed_length) as *mut rt::c_void,
                    old_committed_length.wrapping_sub(new_committed_length),
                    PageAllocatorPermission::NoAccess,
                ) {
                    return ResizeOrGrowResult::Failure;
                }
            }
            // Changing the byte length wouldn't strictly speaking be needed, since
            // the JSArrayBuffer already stores the updated length. This is to keep
            // the BackingStore and JSArrayBuffer in sync.
            AtomicUsize::assign(&raw mut (*this).byte_length, new_byte_length);
            return ResizeOrGrowResult::Success;
        }
        if new_byte_length == AtomicBaseUsize::to_usize(&raw const (*this).byte_length.base.base) {
            // i::set_permissions with size 0 fails on some platforms, so special
            // handling for the case byte_length == new_byte_length == 0 is required.
            return ResizeOrGrowResult::Success;
        }
        // Try to adjust the permissions on the memory.
        if !set_permissions_void(
            get_platform_page_allocator(),
            (*this).buffer_start,
            new_committed_length,
            PageAllocatorPermission::ReadWrite,
        ) {
            return ResizeOrGrowResult::Failure;
        }
        AtomicUsize::assign(&raw mut (*this).byte_length, new_byte_length);
        ResizeOrGrowResult::Success
    }

    /// Commit already reserved memory (for GSAB backing stores (shared)).
    pub unsafe fn grow_in_place(this: *mut Self, isolate: *mut Isolate, new_byte_length: usize) -> ResizeOrGrowResult {
        let page_size = allocate_page_size();
        let mut new_committed_pages: usize = 0;
        let round_return_value = round_up_to_page_size(
            new_byte_length,
            page_size,
            JSArrayBuffer::MAX_BYTE_LENGTH,
            &raw mut new_committed_pages,
        );
        check!(round_return_value, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        let _cmp = cmp_le_impl_usize(new_byte_length, (*this).max_byte_length);
        rt::check!(_cmp, v8_fatal, c"new_byte_length <= max_byte_length_");
        // See comment in grow_wasm_memory_in_place.
        // GrowableSharedArrayBuffer.prototype.grow can be called from several
        // threads. If two threads try to grow() in a racy way, the spec allows the
        // larger grow to throw also if the smaller grow succeeds first. The
        // implementation below doesn't throw in that case - instead, it retries and
        // succeeds. If the larger grow finishes first though, the smaller grow must
        // throw.
        let mut old_byte_length = AtomicBaseUsize::load(&raw const (*this).byte_length.base.base, MEMORY_ORDER_SEQ_CST);
        loop {
            if new_byte_length < old_byte_length {
                // The caller checks for the new_byte_length < old_byte_length case. This
                // can only happen if another thread grew the memory after that.
                return ResizeOrGrowResult::Race;
            }
            if new_byte_length == old_byte_length {
                // i::set_permissions with size 0 fails on some platforms, so special
                // handling for the case old_byte_length == new_byte_length == 0 is
                // required.
                return ResizeOrGrowResult::Success;
            }
            // Try to adjust the permissions on the memory.
            if !set_permissions_void(
                get_platform_page_allocator(),
                (*this).buffer_start,
                new_committed_length,
                PageAllocatorPermission::ReadWrite,
            ) {
                return ResizeOrGrowResult::Failure;
            }
            // compare_exchange_weak updates old_byte_length.
            if AtomicBaseUsize::compare_exchange_weak(
                &raw mut (*this).byte_length.base.base,
                &raw mut old_byte_length,
                new_byte_length,
                MEMORY_ORDER_SEQ_CST,
            ) {
                // Successfully updated both the length and permissions.
                break;
            }
        }
        ResizeOrGrowResult::Success
    }

    /// Create a backing store that wraps existing allocated memory.
    pub unsafe fn wrap_allocation(
        allocation_base: *mut rt::c_void,
        allocation_length: usize,
        deleter: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: *mut rt::c_void,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> UniquePtrBackingStore_2 {
        let is_empty_deleter = rt::fn_address(deleter)
            == rt::fn_address(
                v8_array_buffer::BackingStore::empty_deleter as unsafe fn(*mut rt::c_void, usize, *mut rt::c_void),
            );
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            result,
            /* start */ allocation_base,
            /* length */ allocation_length,
            /* max length */ allocation_length,
            /* capacity */ allocation_length,
            shared,
            StrongAlias::<ResizableFlagTag, bool>::from_move(false),
            StrongAlias::<ImmutableFlagTag, bool>::from_move(false),
            WasmMemoryFlag::NotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::from_move(false),
            StrongAlias::<CustomDeleterTag, bool>::from_move(true),
            StrongAlias::<EmptyDeleterTag, bool>::new(is_empty_deleter),
        );
        *(*result).type_specific_data.deleter() = DeleterInfo { callback: deleter, data: deleter_data };
        if FlagValues::TRACE_BACKING_STORE.to_bool() {
            print_f(
                c"BS:wrap   bs=%p mem=%p (length=%zu)\n".as_ptr(),
                rt::va!(result, Self::buffer_start(result), Self::byte_length(result, MEMORY_ORDER_RELAXED)),
            );
        }
        UniquePtrBackingStore_2::with_p(result)
    }

    /// Create an empty backing store.
    pub unsafe fn empty_backing_store(shared: StrongAlias<SharedFlagTag, bool>) -> UniquePtrBackingStore_2 {
        let result = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            result,
            /* start */ std::ptr::null_mut::<rt::c_void>(),
            /* length */ 0,
            /* max length */ 0,
            /* capacity */ 0,
            shared,
            StrongAlias::<ResizableFlagTag, bool>::from_move(false),
            StrongAlias::<ImmutableFlagTag, bool>::from_move(false),
            WasmMemoryFlag::NotWasm,
            StrongAlias::<HasGuardRegionsTag, bool>::from_move(false),
            StrongAlias::<CustomDeleterTag, bool>::from_move(false),
            StrongAlias::<EmptyDeleterTag, bool>::from_move(false),
        );
        UniquePtrBackingStore_2::with_p(result)
    }

    /// Accessors for type-specific data.
    pub unsafe fn get_v8_api_array_buffer_allocator(this: *mut Self) -> *mut ArrayBufferAllocator {
        check!(!Self::is_wasm_memory(this), c"!is_wasm_memory()");
        let array_buffer_allocator: *mut ArrayBufferAllocator = if Self::holds_shared_ptr_to_allocator(this) {
            (*this).type_specific_data.v8_api_array_buffer_allocator_shared.get()
        } else {
            *(*this).type_specific_data.v8_api_array_buffer_allocator()
        };
        check_not_null!(array_buffer_allocator, c"(array_buffer_allocator) != nullptr");
        array_buffer_allocator
    }

    pub unsafe fn get_shared_wasm_memory_data(this: *const Self) -> *mut SharedWasmMemoryData {
        check!(
            Self::is_wasm_memory(this) && *StrongAlias::<SharedFlagTag, bool>::to_bool(&Self::is_shared(this)),
            c"is_wasm_memory() && is_shared()"
        );
        let shared_wasm_memory_data = *(*this).type_specific_data.shared_wasm_memory_data();
        check_2!(shared_wasm_memory_data, c"shared_wasm_memory_data");
        shared_wasm_memory_data
    }
}

/// Implementation details of GlobalBackingStoreRegistry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalBackingStoreRegistryImpl {
    pub mutex: Mutex,
    pub map: UnorderedMapBackingStore,
}

impl GlobalBackingStoreRegistryImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).map = UnorderedMapBackingStore::new();
    }
}

impl Construct for GlobalBackingStoreRegistryImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GlobalBackingStoreRegistryImpl::construct(this) }
}

pub unsafe fn get_global_backing_store_registry_impl() -> *mut GlobalBackingStoreRegistryImpl {
    if GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD.begin() {
        LeakyObject::<GlobalBackingStoreRegistryImpl>::construct(GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT.p());
        GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD.end();
    }
    LeakyObject::<GlobalBackingStoreRegistryImpl>::get(GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT.p())
}

pub static GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT: rt::Global<LeakyObject<GlobalBackingStoreRegistryImpl>> =
    rt::Global::zeroed();

pub static GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl GlobalBackingStoreRegistry {
    /// Unregister a backing store in the global registry.
    pub unsafe fn unregister(backing_store: *mut BackingStore) {
        if !BackingStore::globally_registered(backing_store) {
            return;
        }
        check!(BackingStore::is_wasm_memory(backing_store), c"backing_store->is_wasm_memory()");
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex));
        let result = UnorderedMapBackingStore::find_ptr(
            &raw mut (*impl_).map,
            &BackingStore::buffer_start(backing_store) as *const *mut rt::c_void as *const *const rt::c_void,
        );
        if !unordered_map::eq::<*const rt::c_void, weak_ptr<BackingStore>>(
            result,
            UnorderedMapBackingStore::end(&raw mut (*impl_).map),
        ) {
            UnorderedMapBackingStore::erase(&raw mut (*impl_).map, result);
        }
        BackingStore::clear_flag(backing_store, BackingStoreFlag::GloballyRegistered);
    }

    /// Purge any shared wasm memory lists that refer to this isolate.
    pub unsafe fn purge(isolate: *mut Isolate) {
        // We need to keep a reference to all backing stores that are inspected
        // in the purging loop below. Otherwise, we might get a deadlock
        // if the temporary backing store reference created in the loop is
        // the last reference. In that case the destructor of the backing store
        // may try to take the &impl->mutex in order to unregister itself.
        rt::scoped!(VectorBackingStore_2, prevent_destruction_under_lock = VectorBackingStore_2::new());
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex));
        // Purge all entries in the map that refer to the given isolate.
        let mut begin = UnorderedMapBackingStore::begin(&raw mut (*impl_).map);
        let end = UnorderedMapBackingStore::end(&raw mut (*impl_).map);
        while !unordered_map::eq::<*const rt::c_void, weak_ptr<BackingStore>>(begin, end) {
            'next: {
                let entry = begin.deref();
                rt::scoped!(
                    shared_ptr<BackingStore>,
                    backing_store = weak_ptr::<BackingStore>::lock(&raw const (*entry).second)
                );
                VectorBackingStore_2::emplace_back_8::<shared_ptr<BackingStore>, *mut shared_ptr<BackingStore>>(
                    &raw mut prevent_destruction_under_lock,
                    &raw mut backing_store,
                );
                if !backing_store.to_bool() {
                    // skip entries where weak ptr is null
                    break 'next;
                }
                check!(BackingStore::is_wasm_memory(backing_store.arrow()), c"backing_store->is_wasm_memory()");
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&BackingStore::is_shared(backing_store.arrow())) {
                    // skip non-shared memory
                    break 'next;
                }
                let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store.arrow());
                // Remove this isolate from the isolates list.
                let isolates = &raw mut (*shared_data).isolates;
                let isolates_it = find_ptr___wrap_iter_2::<*mut *mut Isolate, *mut Isolate, *mut Isolate>(
                    VectorIsolate_2::begin(isolates),
                    VectorIsolate_2::end(isolates),
                    &raw const isolate,
                );
                if !eq_wrap_iter::<*mut Isolate>(isolates_it, VectorIsolate_2::end(isolates)) {
                    *isolates_it.deref() = *VectorIsolate_2::back(isolates);
                    VectorIsolate_2::pop_back(isolates);
                }
            }
            __hash_map_iterator::<HashIteratorVoidPtrHashValueTypeHashNodePtr>::inc(&raw mut begin);
        }
    }

    /// Adds the given memory object to the backing store's weak list
    /// of memory objects and registers the backing store if not yet registered
    /// (under the registry lock).
    pub unsafe fn add_shared_wasm_memory_object(
        isolate: *mut Isolate,
        mut backing_store: shared_ptr<BackingStore>,
        memory_object: DirectHandle<WasmMemoryObject>,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        // Add to the weak array list of shared memory objects in the isolate.
        Isolate::add_shared_wasm_memory(isolate, memory_object);
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex));
        // Register this backing store globally.
        if !BackingStore::globally_registered(backing_store.arrow())
            && !BackingStore::buffer_start(backing_store.arrow()).is_null()
        {
            if FlagValues::TRACE_BACKING_STORE.to_bool() {
                print_f(
                    c"BS:reg    bs=%p mem=%p (length=%zu, capacity=%zu)\n".as_ptr(),
                    rt::va!(
                        backing_store.get(),
                        BackingStore::buffer_start(backing_store.arrow()),
                        BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
                        BackingStore::byte_capacity(backing_store.arrow())
                    ),
                );
            }
            rt::scoped!(weak_ptr<BackingStore>, weak = weak_ptr::<BackingStore>::from_shared_ptr(backing_store));
            let result = UnorderedMapBackingStore::insert_move(
                &raw mut (*impl_).map,
                &mut rt::scoped(PairVoidPtrConstBackingStore::with_u1_6::<weak_ptr<BackingStore>>(
                    BackingStore::buffer_start(backing_store.arrow()),
                    weak,
                ))
                .0,
            );
            check!(result.second, c"result.second");
            BackingStore::set_flag(backing_store.arrow(), BackingStoreFlag::GloballyRegistered);
        }
        // Add the isolate to the list of isolates sharing this backing store.
        let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store.arrow());
        let isolates = &raw mut (*shared_data).isolates;
        let mut free_entry: i32 = -1;
        for i in 0..VectorIsolate_2::size(isolates) {
            if *VectorIsolate_2::index(isolates, i) == isolate {
                return;
            }
            if (*VectorIsolate_2::index(isolates, i)).is_null() {
                free_entry = i as i32;
            }
        }
        if free_entry >= 0 {
            *VectorIsolate_2::index(isolates, free_entry as usize) = isolate;
        } else {
            VectorIsolate_2::push_back(isolates, isolate);
        }
    }

    /// Broadcast updates to all attached memory objects.
    pub unsafe fn broadcast_shared_wasm_memory_grow(isolate: *mut Isolate, backing_store: *const BackingStore) {
        {
            let impl_ = get_global_backing_store_registry_impl();
            // The global lock protects the list of isolates per backing store.
            let _scope_lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*impl_).mutex));
            let shared_data = BackingStore::get_shared_wasm_memory_data(backing_store);
            for other in rt::values(
                VectorIsolate_2::begin(&raw mut (*shared_data).isolates).__i,
                VectorIsolate_2::end(&raw mut (*shared_data).isolates).__i,
            ) {
                if other == isolate {
                    continue;
                }
                StackGuard::request_grow_shared_memory(Isolate::stack_guard(other));
            }
        }
        // Update memory objects in this isolate.
        Self::update_shared_wasm_memory_objects(isolate);
    }

    /// Update all shared memory objects in the given isolate.
    pub unsafe fn update_shared_wasm_memory_objects(isolate: *mut Isolate) {
        // We call here from the stack guard at loop back edges, where we don't want
        // GC to get in the way of loop-related compiler optimizations.
        // TODO(clemensb): This prevents us from updating the external memory via
        // memory_object->managed_backing_store()->update_estimated_size(...). Hence we
        // report too little memory for shared memory in other isolates. We might need
        // a second interrupt type just for updating the external memory.
        let shared_wasm_memories = cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(Isolate::root(
            isolate,
            RootIndex::SharedWasmMemories,
        ));
        let shared_wasm_memories_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(shared_wasm_memories.arrow()));
        for i in 0..shared_wasm_memories_len {
            let mut obj = TaggedHeapObject::new();
            if !WeakArrayList::get(shared_wasm_memories.arrow(), i).base.get_heap_object_with_result(&raw mut obj) {
                continue;
            }
            let memory_object = cast::<TaggedHeapObject, Tagged<WasmMemoryObject>, WasmMemoryObject, HeapObject>(obj);
            let mut shared_ab = <Tagged<JSArrayBuffer>>::new();
            if try_cast_tagged_union::<
                Union<JSArrayBuffer, Undefined>,
                TaggedHeapObject,
                Tagged<JSArrayBuffer>,
                JSArrayBuffer,
                CastTraitsJSArrayBuffer,
                (),
            >(WasmMemoryObject::array_buffer(memory_object.arrow()), &raw mut shared_ab)
                && !*StrongAlias::<ResizableFlagTag, bool>::to_bool(&JSArrayBuffer::is_resizable_by_js(
                    shared_ab.arrow(),
                ))
            {
                // Clear the JSArrayBuffer such that we allocate a fresh one on the next
                // access. Check that the stored backing store is correct, because that
                // will be used to create the new JSArrayBuffer.
                // Only refresh array buffers whose associated Wasm memory actually grew.
                if JSArrayBuffer::byte_length(shared_ab.arrow())
                    < BackingStore::byte_length(
                        CppGCManagedPtr::<BackingStore>::arrow(
                            &mut rt::scoped(WasmMemoryObject::backing_store(memory_object.arrow())).0,
                        ),
                        MEMORY_ORDER_RELAXED,
                    )
                {
                    WasmMemoryObject::set_array_buffer(
                        memory_object.arrow(),
                        TaggedJSArrayBuffer::from_tagged_read_only::<Undefined>(
                            ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }
}
