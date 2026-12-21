// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/backing-store.cc, src/objects/backing-store.h

use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_internal::{GB, MB, ManagedTypeId};
use crate::include::v8_platform::{PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::unordered_map;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::atomic::{
    AtomicBaseBackingStoreFlag, AtomicBaseFalse, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, __cxx_atomic_impl, atomic, memory_order,
};
use crate::lib::functional::function_2;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::{OptionalMutexGuard, optional_2};
use crate::lib::unordered_map::UnorderedMapBackingStore;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBackingStore_2, vector};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_2, check_implies, check_not_null, check_with_msg};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::{
    CustomDeleter, EmptyDeleter, HasGuardRegions, ImmutableFlag, InitializedFlag, ResizableFlag, SharedFlag, eq,
};
use crate::src::common::globals::{AllocationType, GarbageCollectionReason};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::casting::{cast, try_cast_tagged_union};
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::objects::{CastTraitsJSArrayBuffer, Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::sandbox::sandbox::empty_backing_store_buffer;
use crate::src::trap_handler::handler_outside::{register_covered_memory, unregister_covered_memory};
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::allocation::{
    allocate_page_size, allocate_pages, free_pages, get_platform_page_allocator, set_permissions_void,
};
use crate::src::utils::utils::{printf, round_up_to_page_size};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_engine::WasmEngine;
use crate::src::wasm::wasm_limits::MAX_MEMORY64_SIZE;
use crate::src::wasm::wasm_objects::WasmMemoryObject;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer;
#[cfg(feature = "dchecks")]
use crate::{src::wasm::wasm_limits::V8_MAX_WASM_MEMORY32_PAGES, src::wasm::wasm_limits::V8_MAX_WASM_MEMORY64_PAGES};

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
    pub buffer_start: Ptr<rt::c_void>,
    pub byte_length: atomic<usize, __atomic_base<usize>>,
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
    pub flags: atomic<EnumSet<BackingStoreFlag, u16>, AtomicBaseBackingStoreFlag>,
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
    pub unsafe fn v8_api_array_buffer_allocator(&self) -> Ptr<Ptr<ArrayBufferAllocator>> {
        Ptr::new(&raw const self.v8_api_array_buffer_allocator_shared as *mut Ptr<ArrayBufferAllocator>)
    }

    /// For shared Wasm memories, this is a list of all the attached memory
    /// objects, which is needed to grow shared backing stores.
    #[inline(always)]
    pub unsafe fn shared_wasm_memory_data(&self) -> Ptr<Ptr<SharedWasmMemoryData>> {
        Ptr::new(&raw const self.v8_api_array_buffer_allocator_shared as *mut Ptr<SharedWasmMemoryData>)
    }

    /// Custom deleter for the backing stores that wrap memory blocks that are
    /// allocated with a custom allocator.
    #[inline(always)]
    pub unsafe fn deleter(&self) -> Ptr<DeleterInfo> {
        Ptr::new(&raw const self.v8_api_array_buffer_allocator_shared as *mut DeleterInfo)
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Custom deleter for the backing stores that wrap memory blocks that are
/// allocated with a custom allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleterInfo {
    pub callback: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
    pub data: Ptr<rt::c_void>,
}

impl TypeSpecificData {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { v8_api_array_buffer_allocator_shared: rt::room!(shared_ptr<ArrayBufferAllocator>) };
        *this.v8_api_array_buffer_allocator().m() = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl BackingStore {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::BackingStore;

    /// Accessors.
    /// Internally, we treat nullptr as the empty buffer value. However,
    /// externally, we should use the empty_backing_store_buffer() constant for that
    /// purpose as the buffer pointer should always point into the sandbox. As
    /// such, this is the place where we convert between these two.
    #[inline]
    pub unsafe fn buffer_start(&self) -> Ptr<rt::c_void> {
        if !self.buffer_start.is_null() { self.buffer_start } else { empty_backing_store_buffer() }
    }

    #[inline]
    pub unsafe fn byte_length(&self, memory_order: memory_order) -> usize { self.byte_length.load(memory_order) }

    /// Returns the address of the atomic byte length. Used by WebAssembly shared
    /// memories to observe dynamic growth directly from JIT code without writing
    /// to trusted space.
    #[inline]
    pub unsafe fn byte_length_address(&self) -> Ptr<atomic<usize, __atomic_base<usize>>> { self.byte_length.p() }

    #[inline]
    pub unsafe fn max_byte_length(&self) -> usize { self.max_byte_length }

    #[inline]
    pub unsafe fn byte_capacity(&self) -> usize { self.byte_capacity }

    #[inline]
    pub unsafe fn is_shared(&self) -> SharedFlag { SharedFlag::new(self.has_flag(BackingStoreFlag::IsShared)) }

    #[inline]
    pub unsafe fn is_resizable_by_js(&self) -> ResizableFlag {
        ResizableFlag::new(self.has_flag(BackingStoreFlag::IsResizableByJs))
    }

    #[inline]
    pub unsafe fn is_immutable(&self) -> ImmutableFlag {
        ImmutableFlag::new(self.has_flag(BackingStoreFlag::IsImmutable))
    }

    #[inline]
    pub unsafe fn is_wasm_memory(&self) -> bool { self.has_flag(BackingStoreFlag::IsWasmMemory) }

    #[inline]
    pub unsafe fn is_wasm_memory64(&self) -> bool { self.has_flag(BackingStoreFlag::IsWasmMemory64) }

    #[inline]
    pub unsafe fn wasm_memory_flag(&self) -> WasmMemoryFlag {
        if self.is_wasm_memory64() {
            return WasmMemoryFlag::WasmMemory64;
        }
        if self.is_wasm_memory() {
            return WasmMemoryFlag::WasmMemory32;
        }
        WasmMemoryFlag::NotWasm
    }

    #[inline]
    pub unsafe fn has_guard_regions(&self) -> HasGuardRegions {
        HasGuardRegions::new(self.has_flag(BackingStoreFlag::HasGuardRegions))
    }

    #[inline]
    pub unsafe fn set_is_immutable(&self, immutable: bool) {
        if immutable {
            self.set_flag(BackingStoreFlag::IsImmutable);
        } else {
            self.clear_flag(BackingStoreFlag::IsImmutable);
        }
    }

    #[inline]
    // DCHECK_GE(byte_capacity, byte_length);
    pub unsafe fn is_empty(&self) -> bool { self.byte_capacity == 0 }

    /// Returns the size of the external memory owned by this backing store.
    /// It is used for triggering GCs based on the external memory pressure.
    #[inline]
    pub unsafe fn per_isolate_accounting_length(&self) -> usize {
        // TODO(titzer): SharedArrayBuffers and shared WasmMemorys cause problems
        // with accounting for per-isolate external memory. In particular, sharing
        // the same array buffer or memory multiple times, which happens in stress
        // tests, can cause overcounting, leading to GC thrashing. Fix with global
        // accounting?
        if self.has_flag(BackingStoreFlag::IsShared) {
            return 0;
        }
        // Wasm backing stores are already accounted for via the
        // `Managed<BackingStore>` stored in the `WasmMemoryObject`. The latter is
        // referenced from the `JSArrayBuffer` via the
        // `array_buffer_wasm_memory_symbol`. (There's a IfChange -> ThenChange lint
        // check in place for this.)
        if self.is_wasm_memory() {
            return 0;
        }
        // Check if the backing store has an empty deleter. Even if the backing
        // store is freed after GC, it would not free the memory block.
        if self.has_flag(BackingStoreFlag::EmptyDeleter) {
            return 0;
        }
        self.byte_length(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn has_flag(&self, flag: BackingStoreFlag) -> bool {
        self.flags.load(MEMORY_ORDER_RELAXED).contains(flag)
    }

    #[inline]
    pub unsafe fn set_flag(&self, flag: BackingStoreFlag) {
        let mut old_flags = self.flags.load(MEMORY_ORDER_RELAXED);
        while !self.flags.compare_exchange_weak(old_flags.p(), old_flags.bitor(flag), MEMORY_ORDER_RELAXED) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn clear_flag(&self, flag: BackingStoreFlag) {
        let mut old_flags = self.flags.load(MEMORY_ORDER_RELAXED);
        while !self.flags.compare_exchange_weak(old_flags.p(), old_flags.sub(flag), MEMORY_ORDER_RELAXED) {
            // Retry with updated `old_flags`.
        }
    }

    #[inline]
    pub unsafe fn holds_shared_ptr_to_allocator(&self) -> bool {
        self.has_flag(BackingStoreFlag::HoldsSharedPtrToAllocater)
    }

    #[inline]
    pub unsafe fn custom_deleter(&self) -> bool { self.has_flag(BackingStoreFlag::CustomDeleter) }

    #[inline]
    pub unsafe fn globally_registered(&self) -> bool { self.has_flag(BackingStoreFlag::GloballyRegistered) }

    #[inline]
    pub unsafe fn set_page_allocator(&self, mut page_allocator: weak_ptr<PageAllocator>) {
        let _page_allocator = rt::guard(page_allocator.p());
        self.page_allocator.assign_move(page_allocator.p());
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

pub static NEXT_BACKING_STORE_ID: rt::Global<atomic<u32, __atomic_base<u32>>> =
    rt::Global::new(atomic::<u32, __atomic_base<u32>> {
        base: __atomic_base::<u32> {
            base: AtomicBaseFalse::<u32, __cxx_atomic_base_impl<u32>> {
                __a: __cxx_atomic_impl::<u32, __cxx_atomic_base_impl<u32>> {
                    base: __cxx_atomic_base_impl::<u32> { __a_value: 1 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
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
    has_guard_regions: HasGuardRegions,
    wasm_memory: WasmMemoryFlag,
    buffer_start: Ptr<rt::c_void>,
    byte_capacity: usize,
) -> AddressRegion {
    AddressRegion::with_address(
        buffer_start.raw() as usize,
        BackingStore::get_wasm_reservation_size(has_guard_regions, byte_capacity, wasm_memory),
    )
}

pub unsafe fn record_status(isolate: Ptr<Isolate>, status: AllocationStatus) {
    isolate.counters().wasm_memory_allocation_result().add_sample(status as i32);
}

impl BackingStore {
    /// Return the size of the reservation needed for a wasm backing store.
    pub unsafe fn get_wasm_reservation_size(
        has_guard_regions: HasGuardRegions,
        byte_capacity: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> usize {
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        // DCHECK_IMPLIES(is_wasm_memory64 && has_guard_regions, v8_flags.wasm_memory64_trap_handling);
        if *has_guard_regions.to_ref() {
            if is_wasm_memory64 {
                rt::dcheck!(byte_capacity <= MAX_MEMORY64_SIZE);
                return MAX_MEMORY64_SIZE;
            } else {
                const { assert!(FULL_GUARD_SIZE32 >= 4 * GB as usize) };
                rt::dcheck!(byte_capacity <= 4 * GB as usize);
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
    pub isolates: vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>,
}

impl SharedWasmMemoryData {
    #[inline]
    pub unsafe fn construct(&self) {
        self.grow_mutex.construct();
        self.m().isolates = vector::<Ptr<Isolate>, allocator<Ptr<Isolate>>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolates.destroy();
        self.grow_mutex.destroy();
    }
}

impl BackingStore {
    pub unsafe fn construct(
        &self,
        buffer_start: Ptr<rt::c_void>,
        byte_length: usize,
        max_byte_length: usize,
        byte_capacity: usize,
        shared: SharedFlag,
        resizable: ResizableFlag,
        immutable: ImmutableFlag,
        wasm_memory: WasmMemoryFlag,
        has_guard_regions: HasGuardRegions,
        custom_deleter: CustomDeleter,
        empty_deleter: EmptyDeleter,
    ) {
        self.m().buffer_start = buffer_start;
        self.m().byte_length = atomic::<usize, __atomic_base<usize>>::from_value(byte_length);
        self.m().max_byte_length = max_byte_length;
        self.m().byte_capacity = byte_capacity;
        self.m().id = NEXT_BACKING_STORE_ID.p().fetch_add(1, MEMORY_ORDER_SEQ_CST);
        self.m().page_allocator = weak_ptr::<PageAllocator>::new();
        self.m().type_specific_data = TypeSpecificData::new();
        self.m().flags = atomic::<EnumSet<BackingStoreFlag, u16>, AtomicBaseBackingStoreFlag>::new();
        let is_wasm_memory = !matches!(wasm_memory, WasmMemoryFlag::NotWasm);
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        // TODO(v8:11111): RAB / GSAB - Wasm integration.
        rt::dcheck!(!is_wasm_memory64 || is_wasm_memory);
        // DCHECK_IMPLIES(has_guard_regions, is_wasm_memory);
        // DCHECK_IMPLIES(is_wasm_memory, !resizable);
        // DCHECK_IMPLIES(resizable, !custom_deleter);
        // DCHECK_IMPLIES(!is_wasm_memory && !resizable, byte_length == max_byte_length);
        rt::dcheck!(max_byte_length >= byte_length);
        rt::dcheck!(byte_capacity >= max_byte_length);
        // TODO(1445003): Demote to a DCHECK once we found the issue.
        // Wasm memory should never be empty (== zero capacity). Otherwise
        // {JSArrayBuffer::Attach} would replace it by the {empty_backing_store} and we
        // loose information.
        // This is particularly important for shared Wasm memory.
        check_implies!(is_wasm_memory, byte_capacity != 0, c"is_wasm_memory implies byte_capacity != 0");
        let flags = EnumSet::<BackingStoreFlag, u16>::new();
        if *shared.to_ref() {
            flags.add(BackingStoreFlag::IsShared);
        }
        if *resizable.to_ref() {
            flags.add(BackingStoreFlag::IsResizableByJs);
        }
        if *immutable.to_ref() {
            flags.add(BackingStoreFlag::IsImmutable);
        }
        if is_wasm_memory {
            flags.add(BackingStoreFlag::IsWasmMemory);
        }
        if is_wasm_memory64 {
            flags.add(BackingStoreFlag::IsWasmMemory64);
        }
        if *has_guard_regions.to_ref() {
            flags.add(BackingStoreFlag::HasGuardRegions);
        }
        if *custom_deleter.to_ref() {
            flags.add(BackingStoreFlag::CustomDeleter);
        }
        if *empty_deleter.to_ref() {
            flags.add(BackingStoreFlag::EmptyDeleter);
        }
        self.flags.store(flags, MEMORY_ORDER_RELAXED);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        'body: {
            GlobalBackingStoreRegistry::unregister(self.p());
            let _clear_shared_allocator = rt::scoped(ClearSharedAllocator { bs: self.p() });
            if self.buffer_start.is_null() {
                break 'body;
            }
            let free_resizable_memory = move || {
                rt::dcheck!(!self.custom_deleter());
                // DCHECK(is_resizable_by_js() || is_wasm_memory());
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
            allocator.free(self.buffer_start, self.byte_length.to_value());
        }
        self.type_specific_data.destroy();
        self.page_allocator.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearSharedAllocator {
    pub bs: Ptr<BackingStore>,
}

impl ClearSharedAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.bs.holds_shared_ptr_to_allocator() {
            return;
        }
        self.bs.type_specific_data.v8_api_array_buffer_allocator_shared.destroy();
    }
}

impl rt::Destroy for ClearSharedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClearSharedAllocator) { ClearSharedAllocator::destroy(&*this) }
}

impl BackingStore {
    #[cfg(not(feature = "libv8.so"))]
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
        if byte_length > allocator.dyn_max_allocation_size() {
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
                    return allocator.allocate_uninitialized(byte_length);
                }
                allocator.allocate(byte_length)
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

    pub unsafe fn set_allocator_from_isolate(&self, isolate: Ptr<Isolate>) {
        rt::scoped!(shared_ptr<ArrayBufferAllocator>, allocator_shared = isolate.array_buffer_allocator_shared());
        if allocator_shared.to_bool() {
            self.set_flag(BackingStoreFlag::HoldsSharedPtrToAllocater);
            rt::new_at(
                self.type_specific_data.v8_api_array_buffer_allocator_shared.p(),
                shared_ptr::new_move(allocator_shared.p()),
            );
        } else {
            *self.type_specific_data.v8_api_array_buffer_allocator().m() = isolate.array_buffer_allocator();
        }
    }

    /// Tries to allocate `maximum_pages` of memory and commit `initial_pages`.
    ///
    /// If {isolate} is not null, initial failure to allocate the backing store may
    /// trigger GC, after which the allocation is retried. If {isolate} is null, no
    /// GC will be triggered.
    pub unsafe fn try_allocate_and_partially_commit_memory(
        mut isolate: Ptr<Isolate>,
        byte_length: usize,
        max_byte_length: usize,
        mut page_size: usize,
        initial_pages: usize,
        mut maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: SharedFlag,
        has_guard_regions: HasGuardRegions,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Enforce engine limitation on the maximum number of pages.
        if maximum_pages > rt::div(usize::MAX, page_size) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // Cannot reserve 0 pages on some OSes.
        if maximum_pages == 0 {
            maximum_pages = 1;
        }
        if FlagValues::TRACE_BACKING_STORE.to_value() {
            printf(c"BSw:try   %zu pages, %zu max\n".p(), rt::va!(initial_pages, maximum_pages));
        }
        let is_wasm_memory = !matches!(wasm_memory, WasmMemoryFlag::NotWasm);
        // DCHECK_IMPLIES(has_guard_regions, is_wasm_memory);
        // For accounting purposes, whether a GC was necessary.
        let mut did_retry = false;
        let gc_retry =
            BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 { isolate: isolate.p(), did_retry: did_retry.p() };
        let byte_capacity = maximum_pages.wrapping_mul(page_size);
        let mut reservation_size = Self::get_wasm_reservation_size(has_guard_regions, byte_capacity, wasm_memory);
        // --------------------------------------------------------------------------
        // Allocate pages (inaccessible by default).
        // --------------------------------------------------------------------------
        let mut allocation_base: Ptr<rt::c_void> = Ptr::null();
        let group: Ptr<IsolateGroup> =
            if !isolate.is_null() { isolate.isolate_group() } else { IsolateGroup::current() };
        rt::dcheck!(!group.is_null());
        rt::scoped!(
            shared_ptr<PageAllocator>,
            page_allocator_shared_ptr = rt::scoped(group.get_backing_store_page_allocator()).0.lock()
        );
        let mut page_allocator = page_allocator_shared_ptr.get();
        let allocate_pages = BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
            allocation_base: allocation_base.p(),
            page_allocator: page_allocator.p(),
            reservation_size: reservation_size.p(),
            page_size: page_size.p(),
        };
        if !gc_retry.call(allocate_pages.p()) {
            // Page allocator could not reserve enough pages.
            if !isolate.is_null() {
                record_status(isolate, AllocationStatus::OtherFailure);
            }
            if FlagValues::TRACE_BACKING_STORE.to_value() {
                printf(c"BSw:try   failed to allocate pages\n".p(), rt::va!());
            }
            return unique_ptr::new();
        }
        let mut buffer_start = allocation_base.cast::<u8>();
        // --------------------------------------------------------------------------
        // Commit the initial pages (allow read/write).
        // --------------------------------------------------------------------------
        let mut committed_byte_length = initial_pages.wrapping_mul(page_size);
        let commit_memory = BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
            committed_byte_length: committed_byte_length.p(),
            page_allocator: page_allocator.p(),
            buffer_start: buffer_start.p(),
        };
        if !gc_retry.call_2(commit_memory.p()) {
            if FlagValues::TRACE_BACKING_STORE.to_value() {
                printf(
                    c"BSw:try   failed to set permissions (%p, %zu)\n".p(),
                    rt::va!(buffer_start, committed_byte_length),
                );
            }
            free_pages(page_allocator, allocation_base, reservation_size);
            // set_permissions put us over the process memory limit.
            // We return an empty result so that the caller can throw an exception.
            return unique_ptr::new();
        }
        if !isolate.is_null() {
            record_status(
                isolate,
                if did_retry { AllocationStatus::SuccessAfterRetry } else { AllocationStatus::Success },
            );
        }
        let resizable: ResizableFlag =
            if is_wasm_memory { ResizableFlag::new(false) } else { ResizableFlag::new(true) };
        let result = rt::operator_new(size_of::<Self>()).cast::<Self>();
        result.construct(
            buffer_start.cast(),
            byte_length,
            max_byte_length,
            byte_capacity,
            shared,
            resizable,
            ImmutableFlag::new(false),
            wasm_memory,
            has_guard_regions,
            CustomDeleter::new(false),
            EmptyDeleter::new(false),
        );
        if page_allocator_shared_ptr.to_bool() {
            result.set_page_allocator(weak_ptr::from_shared_ptr(page_allocator_shared_ptr));
        }
        if FlagValues::TRACE_BACKING_STORE.to_value() {
            printf(
                c"BSw:alloc bs=%p mem=%p (length=%zu, capacity=%zu, reservation=%zu)\n".p(),
                rt::va!(result, result.buffer_start(), byte_length, byte_capacity, reservation_size),
            );
        }
        unique_ptr::with_ptr(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 {
    pub isolate: Ptr<Ptr<Isolate>>,
    /// Collect garbage and retry.
    pub did_retry: Ptr<bool>,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_3 {
    #[inline]
    pub unsafe fn call(&self, fn_: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure>) -> bool {
        if fn_.call() {
            return true;
        }
        if (*self.isolate).is_null() {
            return false;
        }
        // Collect garbage and retry.
        *self.did_retry.m() = true;
        (*self.isolate).heap_mut().allocator().retry_custom_allocate(
            FunctionRef::new(fn_),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }

    #[inline]
    pub unsafe fn call_2(&self, fn_: Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2>) -> bool {
        if fn_.call() {
            return true;
        }
        if (*self.isolate).is_null() {
            return false;
        }
        // Collect garbage and retry.
        *self.did_retry.m() = true;
        (*self.isolate).heap_mut().allocator().retry_custom_allocate(
            FunctionRef::new(fn_),
            AllocationType::Old,
            GarbageCollectionReason::AllocationFailure,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
    pub allocation_base: Ptr<Ptr<rt::c_void>>,
    pub page_allocator: Ptr<Ptr<PageAllocator>>,
    pub reservation_size: Ptr<usize>,
    pub page_size: Ptr<usize>,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure {
    #[inline]
    pub unsafe fn call(&self) -> bool {
        *self.allocation_base.m() = allocate_pages(
            *self.page_allocator,
            *self.reservation_size,
            *self.page_size,
            PageAllocatorPermission::NoAccess,
            PageAllocatorAllocationHint::new(),
        );
        !(*self.allocation_base).is_null()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
    pub committed_byte_length: Ptr<usize>,
    pub page_allocator: Ptr<Ptr<PageAllocator>>,
    pub buffer_start: Ptr<Ptr<u8>>,
}

impl BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> bool {
        *self.committed_byte_length == 0
            || set_permissions_void(
                *self.page_allocator,
                (*self.buffer_start).cast(),
                *self.committed_byte_length,
                PageAllocatorPermission::ReadWrite,
            )
    }
}

impl BackingStore {
    /// Allocate the backing store for a Wasm memory.
    /// Allocate a backing store for a Wasm memory. Always use the page allocator
    /// and add guard regions.
    pub unsafe fn allocate_wasm_memory(
        isolate: Ptr<Isolate>,
        initial_pages: usize,
        maximum_pages: usize,
        wasm_memory: WasmMemoryFlag,
        shared: SharedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Wasm pages must be a multiple of the allocation page size.
        rt::dcheck!(0 == rt::rem(WASM_PAGE_SIZE, allocate_page_size()));
        rt::dcheck!(initial_pages <= maximum_pages);
        rt::dcheck!(
            maximum_pages
                <= if matches!(wasm_memory, WasmMemoryFlag::WasmMemory32) {
                    V8_MAX_WASM_MEMORY32_PAGES
                } else {
                    V8_MAX_WASM_MEMORY64_PAGES
                }
        );
        rt::dcheck!(matches!(wasm_memory, WasmMemoryFlag::WasmMemory32 | WasmMemoryFlag::WasmMemory64));
        let is_wasm_memory64 = matches!(wasm_memory, WasmMemoryFlag::WasmMemory64);
        let has_guard_regions = HasGuardRegions::new(
            is_trap_handler_enabled()
                && (matches!(wasm_memory, WasmMemoryFlag::WasmMemory32)
                    || (is_wasm_memory64 && V8_FLAGS.wasm_memory64_trap_handling.to_value())),
        );
        let try_allocate = move |maximum_pages: usize| -> unique_ptr<Self, default_delete<Self>> {
            let mut result = Self::try_allocate_and_partially_commit_memory(
                isolate,
                initial_pages.wrapping_mul(WASM_PAGE_SIZE),
                maximum_pages.wrapping_mul(WASM_PAGE_SIZE),
                WASM_PAGE_SIZE,
                initial_pages,
                maximum_pages,
                wasm_memory,
                shared,
                has_guard_regions,
            );
            let _result = rt::guard(result.p());
            if result.to_bool() && *shared.to_ref() {
                let p = rt::operator_new(size_of::<SharedWasmMemoryData>()).cast::<SharedWasmMemoryData>();
                *p.m() = rt::zeroed!(SharedWasmMemoryData);
                p.construct();
                *result.type_specific_data.shared_wasm_memory_data().m() = p;
            }
            core::mem::forget(_result);
            result
        };
        let mut backing_store: unique_ptr<Self, default_delete<Self>> = try_allocate(maximum_pages);
        let _backing_store = rt::guard(backing_store.p());
        // With guard regions we always reserved a fixed
        // number of pages.
        if !backing_store.to_bool() && !*has_guard_regions.to_ref() && maximum_pages.wrapping_sub(initial_pages) >= 4 {
            // Retry with smaller maximum pages at each retry.
            let delta = maximum_pages.wrapping_sub(initial_pages) / 4;
            let mut sizes: [usize; 4] = [
                maximum_pages.wrapping_sub(delta),
                maximum_pages.wrapping_sub(2 * delta),
                maximum_pages.wrapping_sub(3 * delta),
                initial_pages,
            ];
            for reduced_maximum_pages in rt::values_in(sizes.p()) {
                backing_store
                    .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(try_allocate(reduced_maximum_pages)).0));
                if backing_store.to_bool() {
                    break;
                }
            }
        }
        if backing_store.to_bool() && *has_guard_regions.to_ref() {
            let reservation_size = Self::get_wasm_reservation_size(
                backing_store.has_guard_regions(),
                backing_store.byte_capacity(),
                backing_store.wasm_memory_flag(),
            );
            if !register_covered_memory(backing_store.buffer_start().raw() as usize, reservation_size) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Failed to register memory with the trap handler".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
        core::mem::forget(_backing_store);
        backing_store
    }

    /// Allocate a new, larger, backing store for this Wasm memory and copy the
    /// contents of this backing store into it.
    pub unsafe fn copy_wasm_memory(
        &self,
        isolate: Ptr<Isolate>,
        new_pages: usize,
        max_pages: usize,
        wasm_memory: WasmMemoryFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Note that we could allocate uninitialized to save initialization cost here,
        // but since Wasm memories are allocated by the page allocator, the zeroing
        // cost is already built-in.
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, new_backing_store = Self::allocate_wasm_memory(isolate, new_pages, max_pages, wasm_memory, self.is_shared()));
        if !new_backing_store.to_bool() || !eq(new_backing_store.has_guard_regions(), self.has_guard_regions()) {
            return unique_ptr::new();
        }
        if self.byte_length.to_value() > 0 {
            // If the allocation was successful, then the new buffer must be at least
            // as big as the old one.
            // DCHECK_GE(new_pages * wasm::WASM_PAGE_SIZE, byte_length);
            rt::memcpy(new_backing_store.buffer_start(), self.buffer_start, self.byte_length.to_value());
        }
        unique_ptr::new_move(new_backing_store.p())
    }

    /// Attempt to grow this backing store in place.
    /// Try to grow the size of a wasm memory in place, without realloc + copy.
    /// Returns the previous number of pages on success.
    pub unsafe fn grow_wasm_memory_in_place(
        &self,
        isolate: Ptr<Isolate>,
        delta_pages: usize,
        mut max_pages: usize,
        mode: GrowMode,
    ) -> optional_2<usize> {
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
        rt::dcheck!(self.is_wasm_memory());
        max_pages = max_pages.min(self.byte_capacity / WASM_PAGE_SIZE);
        rt::scoped!(OptionalMutexGuard, mutex_guard = OptionalMutexGuard::new());
        if *self.is_shared().to_ref() {
            mutex_guard.emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(
                &mut self.get_shared_wasm_memory_data().grow_mutex.p(),
            ));
        }
        let old_length = self.byte_length.load(MEMORY_ORDER_SEQ_CST);
        let current_pages = old_length / WASM_PAGE_SIZE;
        rt::dcheck!(current_pages <= max_pages);
        // Check if we have exceeded the supplied maximum.
        if matches!(mode, GrowMode::GrowBy) && delta_pages > max_pages.wrapping_sub(current_pages) {
            return optional_2::new();
        }
        let new_pages: usize =
            if matches!(mode, GrowMode::GrowTo) { delta_pages } else { current_pages.wrapping_add(delta_pages) };
        if new_pages <= current_pages {
            return optional_2::from_value_2(current_pages);
        }
        if new_pages > max_pages {
            return optional_2::new();
        }
        let new_length = new_pages.wrapping_mul(WASM_PAGE_SIZE);
        // Try to adjust the permissions on the memory.
        if !set_permissions_void(
            get_platform_page_allocator(),
            self.buffer_start,
            new_length,
            PageAllocatorPermission::ReadWrite,
        ) {
            // This is a nondeterministic failure; mark as such in the WasmEngine (for
            // differential fuzzing).
            WasmEngine::set_had_nondeterminism();
            return optional_2::new();
        }
        self.byte_length.store(new_length, MEMORY_ORDER_SEQ_CST);
        optional_2::from_value_2(current_pages)
    }

    /// Send asynchronous updates to attached memory objects in other isolates
    /// after the backing store has been grown. Memory objects in this
    /// isolate are updated synchronously.
    pub unsafe fn broadcast_shared_wasm_memory_grow(&self, isolate: Ptr<Isolate>) {
        GlobalBackingStoreRegistry::broadcast_shared_wasm_memory_grow(isolate, self.p());
    }

    /// Remove all memory objects in the given isolate that refer to this
    /// backing store.
    pub unsafe fn remove_shared_wasm_memory_objects(isolate: Ptr<Isolate>) {
        GlobalBackingStoreRegistry::purge(isolate);
    }

    /// Update all shared memory objects in this isolate (after a grow operation).
    pub unsafe fn update_shared_wasm_memory_objects(isolate: Ptr<Isolate>) {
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
    pub unsafe fn make_wasm_memory_resizable_by_js(&self, resizable: ResizableFlag) {
        rt::dcheck!(self.is_wasm_memory());
        // Shared memory does not update this flag, because different ABs may share
        // the backing store but with different resizability.
        // DCHECK(!is_shared());
        if *resizable.to_ref() {
            self.set_flag(BackingStoreFlag::IsResizableByJs);
        } else {
            self.clear_flag(BackingStoreFlag::IsResizableByJs);
        }
    }

    /// Commit already reserved memory (for RAB backing stores (not shared)).
    pub unsafe fn resize_in_place(&self, isolate: Ptr<Isolate>, new_byte_length: usize) -> ResizeOrGrowResult {
        let page_size = allocate_page_size();
        let mut new_committed_pages: usize = 0;
        let mut round_return_value =
            round_up_to_page_size(new_byte_length, page_size, JSArrayBuffer::MAX_BYTE_LENGTH, new_committed_pages.p());
        check!(round_return_value, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        rt::dcheck!(new_byte_length <= new_committed_length);
        // DCHECK(!is_shared());
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        sbxcheck_le!(new_byte_length, self.max_byte_length, c"new_byte_length <= max_byte_length_");
        if new_byte_length < self.byte_length.to_value() {
            // Zero the memory so that in case the buffer is grown later, we have
            // zeroed the contents already. This is especially needed for the portion of
            // the memory we're not going to decommit below (since it belongs to a
            // committed page). In addition, we don't rely on all platforms always
            // zeroing decommitted-then-recommitted memory, but zero the memory
            // explicitly here.
            rt::memset(
                self.buffer_start.cast::<u8>().add(new_byte_length).cast::<rt::c_void>(),
                0i32,
                self.byte_length.to_value().wrapping_sub(new_byte_length),
            );
            // Check if we can un-commit some pages.
            let mut old_committed_pages: usize = 0;
            round_return_value = round_up_to_page_size(
                self.byte_length.to_value(),
                page_size,
                JSArrayBuffer::MAX_BYTE_LENGTH,
                old_committed_pages.p(),
            );
            check!(round_return_value, c"round_return_value");
            rt::dcheck!(new_committed_pages <= old_committed_pages);
            if new_committed_pages < old_committed_pages {
                let old_committed_length = old_committed_pages.wrapping_mul(page_size);
                if !set_permissions_void(
                    get_platform_page_allocator(),
                    self.buffer_start.cast::<u8>().add(new_committed_length).cast(),
                    old_committed_length.wrapping_sub(new_committed_length),
                    PageAllocatorPermission::NoAccess,
                ) {
                    return ResizeOrGrowResult::Failure;
                }
            }
            // Changing the byte length wouldn't strictly speaking be needed, since
            // the JSArrayBuffer already stores the updated length. This is to keep
            // the BackingStore and JSArrayBuffer in sync.
            self.byte_length.assign(new_byte_length);
            return ResizeOrGrowResult::Success;
        }
        if new_byte_length == self.byte_length.to_value() {
            // i::set_permissions with size 0 fails on some platforms, so special
            // handling for the case byte_length == new_byte_length == 0 is required.
            return ResizeOrGrowResult::Success;
        }
        // Try to adjust the permissions on the memory.
        if !set_permissions_void(
            get_platform_page_allocator(),
            self.buffer_start,
            new_committed_length,
            PageAllocatorPermission::ReadWrite,
        ) {
            return ResizeOrGrowResult::Failure;
        }
        self.byte_length.assign(new_byte_length);
        ResizeOrGrowResult::Success
    }

    /// Commit already reserved memory (for GSAB backing stores (shared)).
    pub unsafe fn grow_in_place(&self, isolate: Ptr<Isolate>, new_byte_length: usize) -> ResizeOrGrowResult {
        let page_size = allocate_page_size();
        let mut new_committed_pages: usize = 0;
        let round_return_value =
            round_up_to_page_size(new_byte_length, page_size, JSArrayBuffer::MAX_BYTE_LENGTH, new_committed_pages.p());
        check!(round_return_value, c"round_return_value");
        let new_committed_length = new_committed_pages.wrapping_mul(page_size);
        rt::dcheck!(new_byte_length <= new_committed_length);
        // DCHECK(is_shared());
        // Validate the new length against the out-of-sandbox capacity to prevent
        // an in-sandbox corruption from bypassing bounds checks.
        sbxcheck_le!(new_byte_length, self.max_byte_length, c"new_byte_length <= max_byte_length_");
        // See comment in grow_wasm_memory_in_place.
        // GrowableSharedArrayBuffer.prototype.grow can be called from several
        // threads. If two threads try to grow() in a racy way, the spec allows the
        // larger grow to throw also if the smaller grow succeeds first. The
        // implementation below doesn't throw in that case - instead, it retries and
        // succeeds. If the larger grow finishes first though, the smaller grow must
        // throw.
        let mut old_byte_length = self.byte_length.load(MEMORY_ORDER_SEQ_CST);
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
                self.buffer_start,
                new_committed_length,
                PageAllocatorPermission::ReadWrite,
            ) {
                return ResizeOrGrowResult::Failure;
            }
            // compare_exchange_weak updates old_byte_length.
            if self.byte_length.compare_exchange_weak(old_byte_length.p(), new_byte_length, MEMORY_ORDER_SEQ_CST) {
                // Successfully updated both the length and permissions.
                break;
            }
        }
        ResizeOrGrowResult::Success
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Create a backing store that wraps existing allocated memory.
    pub unsafe fn wrap_allocation(
        allocation_base: Ptr<rt::c_void>,
        allocation_length: usize,
        deleter: Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)>,
        deleter_data: Ptr<rt::c_void>,
        shared: SharedFlag,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let is_empty_deleter = rt::fn_address(deleter)
            == rt::fn_address(
                v8_array_buffer::BackingStore::empty_deleter_plain
                    as unsafe fn(*mut rt::c_void, usize, *mut rt::c_void),
            );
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

    /// Create an empty backing store.
    pub unsafe fn empty_backing_store(shared: SharedFlag) -> unique_ptr<Self, default_delete<Self>> {
        let result = rt::operator_new(size_of::<Self>()).cast::<Self>();
        result.construct(
            /* start */ Ptr::null(),
            /* length */ 0,
            /* max length */ 0,
            /* capacity */ 0,
            shared,
            ResizableFlag::new(false),
            ImmutableFlag::new(false),
            WasmMemoryFlag::NotWasm,
            HasGuardRegions::new(false),
            CustomDeleter::new(false),
            EmptyDeleter::new(false),
        );
        unique_ptr::with_ptr(result)
    }

    /// Accessors for type-specific data.
    pub unsafe fn get_v8_api_array_buffer_allocator(&self) -> Ptr<ArrayBufferAllocator> {
        check!(!self.is_wasm_memory(), c"!is_wasm_memory()");
        let array_buffer_allocator: Ptr<ArrayBufferAllocator> = if self.holds_shared_ptr_to_allocator() {
            self.type_specific_data.v8_api_array_buffer_allocator_shared.get()
        } else {
            *self.type_specific_data.v8_api_array_buffer_allocator()
        };
        check_not_null!(array_buffer_allocator, c"(array_buffer_allocator) != nullptr");
        array_buffer_allocator
    }

    pub unsafe fn get_shared_wasm_memory_data(&self) -> Ptr<SharedWasmMemoryData> {
        check!(self.is_wasm_memory() && *self.is_shared().to_ref(), c"is_wasm_memory() && is_shared()");
        let shared_wasm_memory_data = *self.type_specific_data.shared_wasm_memory_data();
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
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().map = UnorderedMapBackingStore::new();
    }
}

pub unsafe fn get_global_backing_store_registry_impl() -> Ptr<GlobalBackingStoreRegistryImpl> {
    if GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD.begin() {
        GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT.p().construct_global_backing_store_registry_impl();
        GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD.end();
    }
    GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT.p().get()
}

pub static GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT: rt::Global<LeakyObject<GlobalBackingStoreRegistryImpl>> =
    rt::Global::zeroed();

pub static GET_GLOBAL_BACKING_STORE_REGISTRY_IMPL_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl GlobalBackingStoreRegistry {
    /// Unregister a backing store in the global registry.
    pub unsafe fn unregister(backing_store: Ptr<BackingStore>) {
        if !backing_store.globally_registered() {
            return;
        }
        check!(backing_store.is_wasm_memory(), c"backing_store->is_wasm_memory()");
        rt::dcheck!(!backing_store.buffer_start().is_null());
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(MutexGuard::new(impl_.mutex.p()));
        let result = impl_.map.find_mut_3(Ptr::to(&mut backing_store.buffer_start()));
        if !unordered_map::eq(result, impl_.map.end_mut()) {
            // DCHECK(!result->second.lock());
            impl_.map.erase(result);
        }
        backing_store.clear_flag(BackingStoreFlag::GloballyRegistered);
    }

    /// Purge any shared wasm memory lists that refer to this isolate.
    pub unsafe fn purge(isolate: Ptr<Isolate>) {
        // We need to keep a reference to all backing stores that are inspected
        // in the purging loop below. Otherwise, we might get a deadlock
        // if the temporary backing store reference created in the loop is
        // the last reference. In that case the destructor of the backing store
        // may try to take the &impl->mutex in order to unregister itself.
        rt::scoped!(VectorBackingStore_2, prevent_destruction_under_lock = VectorBackingStore_2::new());
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(MutexGuard::new(impl_.mutex.p()));
        // Purge all entries in the map that refer to the given isolate.
        let begin = impl_.map.begin_mut();
        let end = impl_.map.end_mut();
        while !unordered_map::eq(begin, end) {
            'next: {
                let entry = begin.deref();
                rt::scoped!(shared_ptr<BackingStore>, backing_store = entry.second.lock());
                prevent_destruction_under_lock
                    .emplace_back_with_arg_3::<Ptr<shared_ptr<BackingStore>>, _>(backing_store.p());
                if !backing_store.to_bool() {
                    // skip entries where weak ptr is null
                    break 'next;
                }
                check!(backing_store.is_wasm_memory(), c"backing_store->is_wasm_memory()");
                if !*backing_store.is_shared().to_ref() {
                    // skip non-shared memory
                    break 'next;
                }
                let shared_data = backing_store.get_shared_wasm_memory_data();
                // Remove this isolate from the isolates list.
                let isolates = shared_data.isolates.p();
                let isolates_it =
                    find_wrap_iter::<_, _, *mut Isolate>(isolates.begin_mut(), isolates.end_mut(), isolate.p());
                if !eq_wrap_iter(isolates_it, isolates.end_mut()) {
                    *isolates_it.deref().m() = *isolates.back_mut();
                    isolates.pop_back();
                }
                // DCHECK_EQ(isolates.end(), std::find(isolates.begin(), isolates.end(), isolate));
            }
            begin.inc();
        }
    }

    /// Adds the given memory object to the backing store's weak list
    /// of memory objects and registers the backing store if not yet registered
    /// (under the registry lock).
    pub unsafe fn add_shared_wasm_memory_object(
        isolate: Ptr<Isolate>,
        mut backing_store: shared_ptr<BackingStore>,
        memory_object: DirectHandle<WasmMemoryObject>,
    ) {
        let _backing_store = rt::guard(backing_store.p());
        // DCHECK(backing_store->is_wasm_memory());
        // DCHECK(backing_store->is_shared());
        // Add to the weak array list of shared memory objects in the isolate.
        isolate.add_shared_wasm_memory(memory_object);
        let impl_ = get_global_backing_store_registry_impl();
        let _scope_lock = rt::scoped(MutexGuard::new(impl_.mutex.p()));
        // Register this backing store globally.
        if !backing_store.globally_registered() && !backing_store.buffer_start().is_null() {
            if FlagValues::TRACE_BACKING_STORE.to_value() {
                printf(
                    c"BS:reg    bs=%p mem=%p (length=%zu, capacity=%zu)\n".p(),
                    rt::va!(
                        backing_store.get(),
                        backing_store.buffer_start(),
                        backing_store.byte_length(MEMORY_ORDER_RELAXED),
                        backing_store.byte_capacity()
                    ),
                );
            }
            rt::scoped!(weak_ptr<BackingStore>, weak = weak_ptr::from_shared_ptr(backing_store));
            let result = impl_.map.insert_move_pair_move::<false>(Ptr::to(
                &mut rt::scoped(pair::<Ptr<rt::c_void>, weak_ptr<BackingStore>>::with_u1_4::<_, false, (), (), ()>(
                    backing_store.buffer_start(),
                    weak,
                ))
                .0,
            ));
            check!(result.second, c"result.second");
            backing_store.set_flag(BackingStoreFlag::GloballyRegistered);
        }
        // Add the isolate to the list of isolates sharing this backing store.
        let shared_data = backing_store.get_shared_wasm_memory_data();
        let isolates = shared_data.isolates.p();
        let mut free_entry: i32 = -1;
        for i in 0..isolates.size() {
            if *isolates.index_mut(i) == isolate {
                return;
            }
            if (*isolates.index_mut(i)).is_null() {
                free_entry = i as i32;
            }
        }
        if free_entry >= 0 {
            *isolates.index_mut(free_entry as usize).m() = isolate;
        } else {
            isolates.push_back_copy(isolate);
        }
    }

    /// Broadcast updates to all attached memory objects.
    pub unsafe fn broadcast_shared_wasm_memory_grow(isolate: Ptr<Isolate>, backing_store: Ptr<BackingStore>) {
        {
            let impl_ = get_global_backing_store_registry_impl();
            // The global lock protects the list of isolates per backing store.
            let _scope_lock = rt::scoped(MutexGuard::new(impl_.mutex.p()));
            let shared_data = backing_store.get_shared_wasm_memory_data();
            for other in rt::values(shared_data.isolates.begin_mut().__i, shared_data.isolates.end_mut().__i) {
                if other == isolate {
                    continue;
                }
                other.stack_guard().request_grow_shared_memory();
            }
        }
        // Update memory objects in this isolate.
        Self::update_shared_wasm_memory_objects(isolate);
    }

    /// Update all shared memory objects in the given isolate.
    pub unsafe fn update_shared_wasm_memory_objects(isolate: Ptr<Isolate>) {
        // We call here from the stack guard at loop back edges, where we don't want
        // GC to get in the way of loop-related compiler optimizations.
        // TODO(clemensb): This prevents us from updating the external memory via
        // memory_object->managed_backing_store()->update_estimated_size(...). Hence we
        // report too little memory for shared memory in other isolates. We might need
        // a second interrupt type just for updating the external memory.
        let shared_wasm_memories =
            cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(isolate.root(RootIndex::SharedWasmMemories));
        let shared_wasm_memories_len = *Ptr::to(&mut shared_wasm_memories.length()).value_move();
        for i in 0..shared_wasm_memories_len {
            let mut obj = TaggedHeapObject::new();
            if !shared_wasm_memories.get(i).get_heap_object_with_result_weak(obj.p()) {
                continue;
            }
            let memory_object = cast::<WasmMemoryObject, HeapObject, _, Tagged<WasmMemoryObject>>(obj);
            let mut shared_ab = <Tagged<JSArrayBuffer>>::new();
            if try_cast_tagged_union::<JSArrayBuffer, _, _, _, CastTraitsJSArrayBuffer, _>(
                memory_object.array_buffer(),
                shared_ab.p(),
            ) && !*shared_ab.is_resizable_by_js().to_ref()
            {
                // Clear the JSArrayBuffer such that we allocate a fresh one on the next
                // access. Check that the stored backing store is correct, because that
                // will be used to create the new JSArrayBuffer.
                // Only refresh array buffers whose associated Wasm memory actually grew.
                // DCHECK_EQ(shared_ab->get_backing_store(), memory_object->backing_store());
                if shared_ab.byte_length()
                    < Ptr::to(&mut rt::scoped(memory_object.backing_store()).0)
                        .arrow_mut()
                        .byte_length(MEMORY_ORDER_RELAXED)
                {
                    memory_object.set_array_buffer(
                        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/backing_store.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
