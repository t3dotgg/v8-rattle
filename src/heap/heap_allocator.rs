// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-allocator-inl.h, src/heap/heap-allocator.cc, src/heap/heap-allocator.h

use std::marker::PhantomData;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::lib::atomic::{
    AtomicBaseFalse, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, __cxx_atomic_impl, atomic,
};
use crate::lib::optional::{OptionalMainAllocator, optional_2};
use crate::opaque::IsNewGenerationTag;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_gt, unreachable};
use crate::src::base::strong_alias::{
    PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize, StrongAlias,
};
use crate::src::common::assert_scope::AllowHeapAllocationInRelease;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason,
    MAX_REGULAR_HEAP_OBJECT_SIZE, is_shared_allocation_type, requested_gc_kind,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedTrustedLargeObjectSpace,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{MainAllocator, NEW_GENERATION_STATIC, OLD_GENERATION_STATIC};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::{Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{should_zap_garbage, zap_code_block};
use crate::src::init::v8::{HEAP_OOM, V8};
use crate::src::objects::casting::try_cast_base_page;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::base_space::BaseSpace, src::heap::mutable_page::MutablePage};

/// Allocator for the main thread. All exposed functions internally call the
/// right bottleneck.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocator {
    pub pending_large_object: atomic<usize, __atomic_base<usize>>,
    pub local_heap: Ptr<LocalHeap>,
    pub heap: Ptr<Heap>,
    pub young_pending_allocations: Ptr<YoungPendingAllocations>,
    pub max_regular_code_object_size: i32,
    pub spaces: [Ptr<Space>; (AllocationSpace::LAST_SPACE as i32 + 1) as usize],
    pub read_only_space: Ptr<ReadOnlySpace>,
    pub new_space_allocator: OptionalMainAllocator,
    pub old_space_allocator: OptionalMainAllocator,
    /// The same two for try_bump_pointer(), or null while inline allocation is off:
    /// allocation trackers want to know of each object, and the area may have room
    /// behind the last one, since a builtin that took one piece for several
    /// objects gives back what it doesn't need.
    pub young_bump_allocator: Ptr<MainAllocator>,
    pub old_bump_allocator: Ptr<MainAllocator>,
    pub trusted_space_allocator: OptionalMainAllocator,
    pub code_space_allocator: OptionalMainAllocator,
    /// Allocators and large-object spaces for the shared spaces. Remain
    /// std::nullopt / nullptr when `!isolate->has_shared_space()`; nullptr
    /// initialization is required so unexpected shared allocations triggered by
    /// in-sandbox corruption fail safely on a null dereference.
    pub shared_space_allocator: OptionalMainAllocator,
    pub shared_trusted_space_allocator: OptionalMainAllocator,
    pub shared_lo_space: Ptr<OldLargeObjectSpace>,
    pub shared_trusted_lo_space: Ptr<SharedTrustedLargeObjectSpace>,
    pub last_young_allocation: optional_2<usize>,
    pub last_young_allocation_pointer: Ptr<usize>,
    /// Specifies how many allocations should be performed until returning
    /// allocation failure (which will eventually lead to garbage collection).
    /// Allocation will fail for any values <=0. See `update_allocation_timeout()`
    /// for how the new timeout is computed.
    pub allocation_timeout: optional_2<i32>,
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.shared_trusted_space_allocator.destroy();
        self.shared_space_allocator.destroy();
        self.code_space_allocator.destroy();
        self.trusted_space_allocator.destroy();
        self.old_space_allocator.destroy();
        self.new_space_allocator.destroy();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationRetryMode {
    LightRetry,
    RetryOrFail,
}

impl AllocationRetryMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::RetryOrFail as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(&self) -> optional_2<i32> { self.allocation_timeout }

    #[inline]
    pub unsafe fn new_space_allocator(&self) -> Ptr<MainAllocator> { self.new_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn old_space_allocator(&self) -> Ptr<MainAllocator> { self.old_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn trusted_space_allocator(&self) -> Ptr<MainAllocator> { self.trusted_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn code_space_allocator(&self) -> Ptr<MainAllocator> { self.code_space_allocator.value_mut_2() }

    #[inline]
    pub unsafe fn shared_space_allocator(&self) -> Ptr<MainAllocator> { self.shared_space_allocator.value_mut_2() }

    // Include the non-inl header before the rest of the headers.

    /// Returns the maximum size a regular (non-large) object can have for the
    /// given allocation type. This takes into account allocating in the code
    /// space, for which the size of the allocatable space per V8 page may depend
    /// on the OS page size at runtime. You may use MAX_REGULAR_HEAP_OBJECT_SIZE as a
    /// constant instead if you know the allocation isn't in the code spaces.
    #[inline(always)]
    pub unsafe fn max_regular_heap_object_size(&self, allocation: AllocationType) -> i32 {
        if matches!(allocation, AllocationType::Code) {
            rt::dcheck!(MemoryChunkLayout::max_regular_code_object_size() == self.max_regular_code_object_size);
            return self.max_regular_code_object_size;
        }
        MAX_REGULAR_HEAP_OBJECT_SIZE
    }

    #[inline(always)]
    pub unsafe fn code_lo_space(&self) -> Ptr<CodeLargeObjectSpace> {
        self.spaces[AllocationSpace::CODE_LO_SPACE as usize].cast()
    }

    #[inline(always)]
    pub unsafe fn lo_space(&self) -> Ptr<OldLargeObjectSpace> { self.spaces[AllocationSpace::LO_SPACE as usize].cast() }

    #[inline(always)]
    pub unsafe fn shared_lo_space(&self) -> Ptr<OldLargeObjectSpace> { self.shared_lo_space }

    #[inline(always)]
    pub unsafe fn new_lo_space(&self) -> Ptr<NewLargeObjectSpace> {
        self.spaces[AllocationSpace::NEW_LO_SPACE as usize].cast()
    }

    #[inline(always)]
    pub unsafe fn read_only_space(&self) -> Ptr<ReadOnlySpace> { self.read_only_space }

    #[inline(always)]
    pub unsafe fn trusted_lo_space(&self) -> Ptr<OldLargeObjectSpace> {
        self.spaces[AllocationSpace::TRUSTED_LO_SPACE as usize].cast()
    }

    #[inline(always)]
    pub unsafe fn shared_trusted_lo_space(&self) -> Ptr<OldLargeObjectSpace> { self.shared_trusted_lo_space.cast() }

    #[inline(always)]
    pub unsafe fn pending_large_object(&self) -> usize { self.pending_large_object.load(MEMORY_ORDER_ACQUIRE) }

    #[inline(always)]
    pub unsafe fn can_allocate_in_read_only_space(&self) -> bool { self.read_only_space().writable() }

    /// Supports all `AllocationType` types. Use when type is statically known.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn allocate_raw<const TYPE: u8>(
        &self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        // DCHECK(!heap->is_in_gc());
        // DCHECK(AllowHandleAllocation::is_allowed());
        // DCHECK(AllowHeapAllocation::is_allowed());
        check!(AllowHeapAllocationInRelease::is_allowed::<4, 0>(), c"AllowHeapAllocationInRelease::IsAllowed()");
        // DCHECK(local_heap->is_running());
        // We need to have entered the isolate before allocating.
        // DCHECK_EQ(Isolate::from_heap(heap), Isolate::try_get_current());
        if FlagValues::SINGLE_GENERATION.value() && TYPE == AllocationType::Young as u8 {
            return self.allocate_raw_allocation_type(
                size_in_bytes,
                AllocationType::Old,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if self.allocation_timeout.has_value() && self.reached_allocation_timeout() {
            return AllocationResult::failure();
        }
        if self.heap.can_safepoint() {
            self.local_heap.safepoint();
        }
        let large_object_threshold = self.max_regular_heap_object_size(AllocationType::from_raw(TYPE)) as usize;
        let large_object = size_in_bytes as usize > large_object_threshold;
        let mut object = TaggedHeapObject::new();
        let allocation: AllocationResult = if large_object {
            self.allocate_raw_large_internal(size_in_bytes, AllocationType::from_raw(TYPE), origin, alignment, hint)
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = SafeHeapObjectSize::new(size_in_bytes as u32);
            match AllocationType::from_raw(TYPE) {
                AllocationType::Young => {
                    self.new_space_allocator.arrow_mut().allocate_raw(regular_size_in_bytes, alignment, origin, hint)
                }
                AllocationType::Map | AllocationType::Old => {
                    self.old_space_allocator.arrow_mut().allocate_raw(regular_size_in_bytes, alignment, origin, hint)
                }
                AllocationType::Code => self.code_space_allocator.arrow_mut().allocate_raw(
                    regular_size_in_bytes,
                    AllocationAlignment::TaggedAligned,
                    origin,
                    hint,
                ),
                AllocationType::ReadOnly => self.read_only_space().allocate_raw(size_in_bytes, alignment),
                AllocationType::SharedMap | AllocationType::SharedOld => {
                    self.shared_space_allocator.arrow_mut().allocate_raw(regular_size_in_bytes, alignment, origin, hint)
                }
                AllocationType::Trusted => self.trusted_space_allocator.arrow_mut().allocate_raw(
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
                AllocationType::SharedTrusted => self.shared_trusted_space_allocator.arrow_mut().allocate_raw(
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
            }
        };
        if allocation.to::<HeapObject, _>(object.p()) {
            if should_zap_garbage() && AllocationType::Code == AllocationType::from_raw(TYPE) {
                zap_code_block(object.address(), size_in_bytes);
            }
            if self.local_heap.is_main_thread() {
                for tracker in
                    rt::each(self.heap.allocation_trackers.begin_mut().__i, self.heap.allocation_trackers.end_mut().__i)
                {
                    (*tracker).allocation_event(object.address(), size_in_bytes);
                }
            }
        }
        allocation
    }

    /// Supports all `AllocationType` types and allows specifying retry handling.
    #[inline(always)]
    pub unsafe fn allocate_raw_with<const MODE: u32>(
        &self,
        mut size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        size = size;
        let object = self.try_bump_pointer(size, allocation, alignment);
        if object != NULL_ADDRESS {
            return HeapObject::from_address(object);
        }
        self.allocate_raw_or_retry(AllocationRetryMode::from_raw(MODE), size, allocation, origin, alignment, hint)
    }

    /// Supports all `AllocationType` types.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn allocate_raw_allocation_type(
        &self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        match type_ {
            AllocationType::Young => {
                self.allocate_raw::<{ AllocationType::Young as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Old => {
                self.allocate_raw::<{ AllocationType::Old as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Code => {
                self.allocate_raw::<{ AllocationType::Code as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Map => {
                self.allocate_raw::<{ AllocationType::Map as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::ReadOnly => {
                self.allocate_raw::<{ AllocationType::ReadOnly as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedMap => {
                self.allocate_raw::<{ AllocationType::SharedMap as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedOld => {
                self.allocate_raw::<{ AllocationType::SharedOld as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Trusted => {
                self.allocate_raw::<{ AllocationType::Trusted as u8 }>(size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedTrusted => {
                self.allocate_raw::<{ AllocationType::SharedTrusted as u8 }>(size_in_bytes, origin, alignment, hint)
            }
        }
    }

    /// Allocates in the linear allocation area of the young or the old space if
    /// nothing else has to be done, or gives null. AllocateRaw() does the same and
    /// everything else.
    #[inline(always)]
    pub unsafe fn try_bump_pointer(
        &self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> usize {
        // There is something to do for each allocation.
        NULL_ADDRESS
    }

    pub unsafe fn construct(&self, local_heap: Ptr<LocalHeap>) {
        self.m().pending_large_object = atomic::<usize, __atomic_base<usize>>::from_value(NULL_ADDRESS);
        self.m().local_heap = local_heap;
        self.m().heap = local_heap.heap();
        self.m().young_pending_allocations = Ptr::null();
        self.m().max_regular_code_object_size = 0;
        self.m().read_only_space = Ptr::null();
        self.new_space_allocator.construct();
        self.old_space_allocator.construct();
        self.m().young_bump_allocator = Ptr::null();
        self.m().old_bump_allocator = Ptr::null();
        self.trusted_space_allocator.construct();
        self.code_space_allocator.construct();
        self.shared_space_allocator.construct();
        self.shared_trusted_space_allocator.construct();
        self.m().shared_lo_space = Ptr::null();
        self.m().shared_trusted_lo_space = Ptr::null();
        self.m().last_young_allocation = optional_2::<usize>::new();
        self.m().last_young_allocation_pointer = Ptr::null();
        self.m().allocation_timeout = optional_2::<i32>::new();
    }

    /// Set up all LABs for this LocalHeap.
    pub unsafe fn setup(&self) {
        self.m().max_regular_code_object_size = MemoryChunkLayout::max_regular_code_object_size();
        let mut i = AllocationSpace::FIRST_SPACE as i32;
        while i <= AllocationSpace::LAST_SPACE as i32 {
            *self.spaces.p().cast::<Ptr<Space>>().offset(i as isize).m() = self.heap.space(i);
            i += 1;
        }
        if (!self.heap.new_space().is_null() || FlagValues::STICKY_MARK_BITS.to_value())
            && self.local_heap.is_main_thread()
        {
            let new_allocation_info = self.heap.isolate().isolate_data_mut().new_allocation_info();
            self.m().young_pending_allocations = self.heap.young_pending_allocations();
            self.new_space_allocator.emplace_2::<_, SpaceWithLinearArea, StrongAlias<IsNewGenerationTag, bool>, _, Ptr<LocalHeap>, StrongAlias<IsNewGenerationTag, bool>, Ptr<LinearAllocationArea>>(self.local_heap.p(), Ptr::to(&mut if FlagValues::STICKY_MARK_BITS.to_value() { self.heap.sticky_space().cast() } else { self.heap.new_space().cast() }), NEW_GENERATION_STATIC.p(), new_allocation_info.p());
        }
        if self.local_heap.is_main_thread() {
            self.m().last_young_allocation_pointer =
                Ptr::new(self.heap.isolate().isolate_data_mut().last_young_allocation_address() as *mut usize);
        } else {
            self.last_young_allocation.emplace::<Ptr<usize>>(NULL_ADDRESS_STATIC.p());
            self.m().last_young_allocation_pointer = self.last_young_allocation.value_mut();
        }
        let old_allocation_info: Ptr<LinearAllocationArea> = if self.local_heap.is_main_thread() {
            self.heap.isolate().isolate_data_mut().old_allocation_info()
        } else {
            Ptr::null()
        };
        self.old_space_allocator.emplace_2::<_, _, StrongAlias<IsNewGenerationTag, bool>, _, Ptr<LocalHeap>, StrongAlias<IsNewGenerationTag, bool>, Ptr<LinearAllocationArea>>(self.local_heap.p(), Ptr::to(&mut self.heap.old_space()), OLD_GENERATION_STATIC.p(), old_allocation_info.p());
        self.trusted_space_allocator.emplace(
            self.local_heap.p(),
            Ptr::to(&mut self.heap.trusted_space()),
            OLD_GENERATION_STATIC.p(),
        );
        self.code_space_allocator.emplace(
            self.local_heap.p(),
            Ptr::to(&mut self.heap.code_space()),
            OLD_GENERATION_STATIC.p(),
        );
        if self.heap.isolate().has_shared_space() {
            self.shared_space_allocator.emplace(
                self.local_heap.p(),
                Ptr::to(&mut self.heap.shared_allocation_space()),
                OLD_GENERATION_STATIC.p(),
            );
            self.m().shared_lo_space = self.heap.shared_lo_allocation_space();
            self.shared_trusted_space_allocator.emplace(
                self.local_heap.p(),
                Ptr::to(&mut self.heap.shared_trusted_allocation_space()),
                OLD_GENERATION_STATIC.p(),
            );
            self.m().shared_trusted_lo_space = self.heap.shared_trusted_lo_allocation_space();
        }
        self.update_bump_allocators();
    }

    /// Has to be called when inline allocation is switched on or off.
    pub unsafe fn update_bump_allocators(&self) {
        let is_on = self.heap.is_inline_allocation_enabled();
        self.m().young_bump_allocator =
            if is_on && self.new_space_allocator.to_bool_2() && !FlagValues::SINGLE_GENERATION.to_value() {
                self.new_space_allocator.deref_mut_2()
            } else {
                Ptr::null()
            };
        self.m().old_bump_allocator = if is_on && self.old_space_allocator.to_bool_2() {
            self.old_space_allocator.deref_mut_2()
        } else {
            Ptr::null()
        };
    }

    pub unsafe fn set_read_only_space(&self, read_only_space: Ptr<ReadOnlySpace>) {
        self.m().read_only_space = read_only_space;
    }

    pub unsafe fn allocate_raw_large_internal(
        &self,
        size_in_bytes: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        rt::dcheck!(size_in_bytes > self.max_regular_heap_object_size(allocation));
        let allocation_result: AllocationResult = match allocation {
            AllocationType::Young => self.new_lo_space().allocate_raw(self.local_heap, size_in_bytes, hint),
            AllocationType::Old => self.lo_space().allocate_raw(self.local_heap, size_in_bytes, hint),
            AllocationType::Code => self.code_lo_space().allocate_raw(self.local_heap, size_in_bytes, hint),
            AllocationType::SharedOld => self.shared_lo_space().allocate_raw(self.local_heap, size_in_bytes, hint),
            AllocationType::Trusted => self.trusted_lo_space().allocate_raw(self.local_heap, size_in_bytes, hint),
            AllocationType::SharedTrusted => {
                self.shared_trusted_lo_space().allocate_raw(self.local_heap, size_in_bytes, hint)
            }
            AllocationType::Map | AllocationType::ReadOnly | AllocationType::SharedMap => unreachable!(),
        };
        if !allocation_result.is_failure() {
            let allocated_size = size_in_bytes;
            self.heap.add_total_allocated_bytes(allocated_size as usize);
            self.update_pending_large_object(allocation_result.to_object(), allocation);
        }
        allocation_result
    }

    pub unsafe fn update_pending_large_object(&self, object: TaggedHeapObject, allocation: AllocationType) {
        let addr = object.address();
        self.pending_large_object.store(addr, MEMORY_ORDER_RELEASE);
        if matches!(allocation, AllocationType::Young) && !self.young_pending_allocations.is_null() {
            self.young_pending_allocations.update_large_object(addr);
        }
    }

    pub unsafe fn reset_pending_large_object(&self) {
        self.pending_large_object.store(NULL_ADDRESS, MEMORY_ORDER_RELEASE);
        if !self.young_pending_allocations.is_null() {
            self.young_pending_allocations.remove_large_object();
        }
    }
}

#[inline]
pub unsafe fn allocation_type_to_gc_space(type_: AllocationType) -> AllocationSpace {
    match type_ {
        AllocationType::Young => AllocationSpace::NEW_SPACE,
        AllocationType::Old
        | AllocationType::Code
        | AllocationType::Map
        | AllocationType::Trusted
        | AllocationType::SharedMap
        | AllocationType::SharedOld
        | AllocationType::SharedTrusted => {
            // OLD_SPACE indicates full GC.
            AllocationSpace::OLD_SPACE
        }
        AllocationType::ReadOnly => unreachable!(),
    }
}

impl HeapAllocator {
    pub unsafe fn collect_garbage(&self, allocation: AllocationType, gc_reason: GarbageCollectionReason) {
        if is_shared_allocation_type(allocation) {
            let isolate = self.heap.isolate();
            if isolate.shared_space_isolate() == isolate && self.local_heap.is_main_thread() {
                let space_to_gc = allocation_type_to_gc_space(allocation);
                self.heap.collect_garbage(
                    space_to_gc,
                    gc_reason,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(false),
                    PerformIneffectiveMarkCompactCheck::new(true),
                );
            } else {
                isolate
                    .shared_space_isolate()
                    .heap_mut()
                    .trigger_and_wait_for_gc_from_background_thread(self.local_heap, requested_gc_kind::MAJOR);
            }
        } else if self.local_heap.is_main_thread() {
            // On the main thread we can directly start the GC.
            let space_to_gc = allocation_type_to_gc_space(allocation);
            self.heap.collect_garbage(
                space_to_gc,
                gc_reason,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(false),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        } else {
            // Request GC from main thread.
            self.heap.trigger_and_wait_for_gc_from_background_thread(self.local_heap, requested_gc_kind::MAJOR);
        }
    }

    pub unsafe fn collect_all_available_garbage(&self, allocation: AllocationType) {
        if is_shared_allocation_type(allocation) {
            let isolate = self.heap.isolate();
            if isolate.shared_space_isolate() == isolate && self.local_heap.is_main_thread() {
                self.heap.collect_all_available_garbage(GarbageCollectionReason::LastResort);
            } else {
                isolate
                    .shared_space_isolate()
                    .heap_mut()
                    .trigger_and_wait_for_gc_from_background_thread(self.local_heap, requested_gc_kind::LAST_RESORT);
            }
        } else if self.local_heap.is_main_thread() {
            self.heap.collect_all_available_garbage(GarbageCollectionReason::LastResort);
        } else {
            // Request GC from main thread.
            self.heap.trigger_and_wait_for_gc_from_background_thread(self.local_heap, requested_gc_kind::LAST_RESORT);
        }
    }

    /// allocate_raw_with() where try_bump_pointer() didn't do.
    #[inline(never)]
    pub unsafe fn allocate_raw_or_retry(
        &self,
        mode: AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        let result = self.allocate_raw_allocation_type(size, allocation, origin, alignment, hint);
        let mut object = TaggedHeapObject::new();
        if result.to::<HeapObject, _>(object.p()) {
            return object;
        }
        self.allocate_raw_slow_path(mode, size, allocation, origin, alignment, hint)
    }

    pub unsafe fn allocate_raw_slow_path(
        &self,
        retry_mode: AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        let mut result = AllocationResult::new();
        let allocate = {
            let result = result.p();
            move || -> bool {
                // Initially flags on the LocalHeap are always disabled. They are only
                // active while this method is running.
                rt::dcheck!(!self.local_heap.is_retry_of_failed_allocation());
                self.local_heap.set_retry_of_failed_allocation(true);
                *result.m() = self.allocate_raw_allocation_type(size, allocation, origin, alignment, hint);
                self.local_heap.set_retry_of_failed_allocation(false);
                !result.is_failure()
            }
        };
        if matches!(retry_mode, AllocationRetryMode::LightRetry) {
            self.retry_custom_allocate_light(
                rt::function_ref!(allocate()),
                allocation,
                GarbageCollectionReason::AllocationFailure,
            );
        } else {
            rt::dcheck!(matches!(retry_mode, AllocationRetryMode::RetryOrFail));
            self.retry_custom_allocate_or_fail(
                rt::function_ref!(allocate()),
                allocation,
                GarbageCollectionReason::AllocationFailure,
            );
        }
        let mut object = TaggedHeapObject::new();
        if result.to::<HeapObject, _>(object.p()) {
            return object;
        }
        TaggedHeapObject::new()
    }

    /// Returns true if a large object can be resized in-place to
    /// |new_object_size|. On failure the return value is false.
    pub unsafe fn try_resize_large_object(
        &self,
        object: TaggedHeapObject,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        if !V8_FLAGS.resize_large_object.to_value() {
            return false;
        }
        let mut page = Ptr::<LargePage>::null();
        if !try_cast_base_page::<_, CastTraitsLargePage>(
            BasePage::from_heap_object_isolate(self.heap.isolate(), object),
            page.p(),
        ) {
            return false;
        }
        rt::dcheck!(
            matches!(BaseSpace::identity(&*MutablePage::owner(&*page)), AllocationSpace::NEW_LO_SPACE)
                || matches!(BaseSpace::identity(&*MutablePage::owner(&*page)), AllocationSpace::LO_SPACE)
        );
        rt::dcheck!(BasePage::is_large(&*page));
        rt::dcheck!(BasePage::area_size(&*page) == old_object_size);
        check_gt!(new_object_size, old_object_size, c"new_object_size > old_object_size");
        if !self.heap.memory_allocator_mut().resize_large_page(page, old_object_size, new_object_size) {
            if V8_FLAGS.trace_resize_large_object.to_value() {
                self.heap.isolate().print_with_timestamp(
                    c"resizing large object failed: allocation could not be extended\n".p(),
                    rt::va!(),
                );
            }
            return false;
        }
        let large_space = page.owner().cast::<LargeObjectSpace>();
        large_space.update_accounting_after_resizing_object(old_object_size, new_object_size);
        true
    }

    /// Make all LABs iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(&self) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        }
        self.old_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        self.trusted_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        self.code_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        if self.shared_space_allocator.to_bool_2() {
            self.shared_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        }
        if self.shared_trusted_space_allocator.to_bool_2() {
            self.shared_trusted_space_allocator.arrow_mut().make_linear_allocation_area_iterable();
        }
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation with sticky mark bits.
    pub unsafe fn mark_linear_allocation_areas_black(&self) {
        // DCHECK(!v8_flags.black_allocated_pages);
        self.old_space_allocator.arrow_mut().mark_linear_allocation_area_black();
        self.trusted_space_allocator.arrow_mut().mark_linear_allocation_area_black();
        self.code_space_allocator.arrow_mut().mark_linear_allocation_area_black();
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation with sticky mark bits.
    pub unsafe fn mark_shared_linear_allocation_areas_black(&self) {
        // DCHECK(!v8_flags.black_allocated_pages);
        if self.shared_space_allocator.to_bool_2() {
            self.shared_space_allocator.arrow_mut().mark_linear_allocation_area_black();
        }
        if self.shared_trusted_space_allocator.to_bool_2() {
            self.shared_trusted_space_allocator.arrow_mut().mark_linear_allocation_area_black();
        }
    }

    /// Free linear allocation areas and reset free-lists.
    pub unsafe fn free_linear_allocation_areas_and_reset_free_lists(&self) {
        // DCHECK(v8_flags.black_allocated_pages);
        self.old_space_allocator.arrow_mut().free_linear_allocation_area_and_reset_free_list();
        self.trusted_space_allocator.arrow_mut().free_linear_allocation_area_and_reset_free_list();
        self.code_space_allocator.arrow_mut().free_linear_allocation_area_and_reset_free_list();
    }

    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(&self) {
        // DCHECK(v8_flags.black_allocated_pages);
        if self.shared_space_allocator.to_bool_2() {
            self.shared_space_allocator.arrow_mut().free_linear_allocation_area_and_reset_free_list();
        }
        if self.shared_trusted_space_allocator.to_bool_2() {
            self.shared_trusted_space_allocator.arrow_mut().free_linear_allocation_area_and_reset_free_list();
        }
    }

    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn free_linear_allocation_areas(&self) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().free_linear_allocation_area();
        }
        self.old_space_allocator.arrow_mut().free_linear_allocation_area();
        self.trusted_space_allocator.arrow_mut().free_linear_allocation_area();
        self.code_space_allocator.arrow_mut().free_linear_allocation_area();
        if self.shared_space_allocator.to_bool_2() {
            self.shared_space_allocator.arrow_mut().free_linear_allocation_area();
        }
        if self.shared_trusted_space_allocator.to_bool_2() {
            self.shared_trusted_space_allocator.arrow_mut().free_linear_allocation_area();
        }
        self.reset_pending_large_object();
    }

    pub unsafe fn publish_pending_allocations(&self) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().move_original_top_forward();
        }
        self.old_space_allocator.arrow_mut().move_original_top_forward();
        self.trusted_space_allocator.arrow_mut().move_original_top_forward();
        self.code_space_allocator.arrow_mut().move_original_top_forward();
        self.reset_pending_large_object();
    }

    pub unsafe fn add_allocation_observer(
        &self,
        observer: Ptr<AllocationObserver>,
        new_space_observer: Ptr<AllocationObserver>,
    ) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().add_allocation_observer(new_space_observer);
        }
        if !self.new_lo_space().is_null() {
            self.new_lo_space().add_allocation_observer(new_space_observer);
        }
        self.old_space_allocator.arrow_mut().add_allocation_observer(observer);
        self.lo_space().add_allocation_observer(observer);
        self.trusted_space_allocator.arrow_mut().add_allocation_observer(observer);
        self.trusted_lo_space().add_allocation_observer(observer);
        self.code_space_allocator.arrow_mut().add_allocation_observer(observer);
        self.code_lo_space().add_allocation_observer(observer);
    }

    pub unsafe fn remove_allocation_observer(
        &self,
        observer: Ptr<AllocationObserver>,
        new_space_observer: Ptr<AllocationObserver>,
    ) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().remove_allocation_observer(new_space_observer);
        }
        if !self.new_lo_space().is_null() {
            self.new_lo_space().remove_allocation_observer(new_space_observer);
        }
        self.old_space_allocator.arrow_mut().remove_allocation_observer(observer);
        self.lo_space().remove_allocation_observer(observer);
        self.trusted_space_allocator.arrow_mut().remove_allocation_observer(observer);
        self.trusted_lo_space().remove_allocation_observer(observer);
        self.code_space_allocator.arrow_mut().remove_allocation_observer(observer);
        self.code_lo_space().remove_allocation_observer(observer);
    }

    pub unsafe fn pause_allocation_observers(&self) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().pause_allocation_observers();
        }
        self.old_space_allocator.arrow_mut().pause_allocation_observers();
        self.trusted_space_allocator.arrow_mut().pause_allocation_observers();
        self.code_space_allocator.arrow_mut().pause_allocation_observers();
    }

    pub unsafe fn resume_allocation_observers(&self) {
        if self.new_space_allocator.to_bool_2() {
            self.new_space_allocator.arrow_mut().resume_allocation_observers();
        }
        self.old_space_allocator.arrow_mut().resume_allocation_observers();
        self.trusted_space_allocator.arrow_mut().resume_allocation_observers();
        self.code_space_allocator.arrow_mut().resume_allocation_observers();
    }

    pub unsafe fn initialize_once_per_process() { Self::set_allocation_gc_interval(V8_FLAGS.gc_interval.to_value()); }

    pub unsafe fn set_allocation_gc_interval(allocation_gc_interval: i32) {
        ALLOCATION_GC_INTERVAL.p().store(allocation_gc_interval, MEMORY_ORDER_RELAXED);
    }
}

pub static ALLOCATION_GC_INTERVAL: rt::Global<atomic<i32, __atomic_base<i32>>> =
    rt::Global::new(atomic::<i32, __atomic_base<i32>> {
        base: __atomic_base::<i32> {
            base: AtomicBaseFalse::<i32, __cxx_atomic_base_impl<i32>> {
                __a: __cxx_atomic_impl::<i32, __cxx_atomic_base_impl<i32>> {
                    base: __cxx_atomic_base_impl::<i32> { __a_value: -1 },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
        _of: PhantomData,
    });

impl HeapAllocator {
    /// See `allocation_timeout`.
    pub unsafe fn set_allocation_timeout(&self, allocation_timeout: i32) {
        if allocation_timeout > 0 {
            self.m().allocation_timeout = optional_2::from_value_2(allocation_timeout);
        } else {
            self.allocation_timeout.reset();
        }
    }

    pub unsafe fn update_allocation_timeout(&self) {
        if V8_FLAGS.random_gc_interval.to_value() > 0 {
            let new_timeout = self
                .heap
                .isolate()
                .fuzzer_rng()
                .next_int_with_max(V8_FLAGS.random_gc_interval.to_value())
                .wrapping_add(1);
            // Reset the allocation timeout, but make sure to allow at least a few
            // allocations after a collection. The reason for this is that we have a lot
            // of allocation sequences and we assume that a garbage collection will
            // allow the subsequent allocation attempts to go through.
            let few_allocations_headroom: i32 = 6;
            let timeout = few_allocations_headroom.max(new_timeout);
            self.set_allocation_timeout(timeout);
            // DCHECK(allocation_timeout.has_value());
            return;
        }
        let timeout = ALLOCATION_GC_INTERVAL.p().load(MEMORY_ORDER_RELAXED);
        self.set_allocation_timeout(timeout);
    }

    pub unsafe fn reached_allocation_timeout(&self) -> bool {
        // DCHECK(allocation_timeout.has_value());
        if self.heap.always_allocate() || self.local_heap.is_retry_of_failed_allocation() {
            return false;
        }
        self.m().allocation_timeout =
            optional_2::from_value_2((*self.allocation_timeout.value_mut()).wrapping_sub(1).max(0));
        *self.allocation_timeout.value_mut() <= 0
    }

    pub unsafe fn heap_for_allocation(&self, allocation: AllocationType) -> Ptr<Heap> {
        if is_shared_allocation_type(allocation) {
            self.heap.isolate().shared_space_isolate().heap_mut()
        } else {
            self.heap
        }
    }

    pub unsafe fn retry_custom_allocate(
        &self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        if self.collect_garbage_and_retry_allocation(allocate, allocation, gc_reason) {
            return true;
        }
        // In the case of young allocations, the GCs above were minor GCs. Try "light"
        // full GCs before performing the last-resort GCs.
        if matches!(allocation, AllocationType::Young) {
            if self.collect_garbage_and_retry_allocation(allocate, AllocationType::Old, gc_reason) {
                return true;
            }
        }
        // Perform last resort GC. This call will clear more caches and perform more
        // GCs. It will also enforce the heap limit if still violated.
        self.collect_all_available_garbage(allocation);
        allocate.call()
    }

    pub unsafe fn retry_custom_allocate_or_fail(
        &self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) {
        if self.retry_custom_allocate(allocate, allocation, gc_reason) {
            return;
        }
        V8::fatal_process_out_of_memory(self.heap.isolate(), c"CALL_AND_RETRY_LAST".p(), HEAP_OOM.p())
    }

    pub unsafe fn retry_custom_allocate_light(
        &self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        rt::dcheck!(!matches!(allocation, AllocationType::Young));
        let result = self.collect_garbage_and_retry_allocation(allocate, allocation, gc_reason);
        if result {
            return result;
        }
        if self.heap_for_allocation(allocation).reached_heap_limit() {
            self.collect_all_available_garbage(allocation);
            return allocate.call();
        }
        false
    }

    /// Performs a GC and retries the allocation in a loop. The caller of this
    /// method needs to perform the heap limit check.
    pub unsafe fn collect_garbage_and_retry_allocation(
        &self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        for _ in 0..2i32 {
            if !matches!(allocation, AllocationType::Young)
                && self.heap_for_allocation(allocation).has_consecutive_ineffective_mark_compact()
            {
                return false;
            }
            // Skip the heap limit check in the GC. The heap limit needs to be enforced
            // by the caller.
            self.collect_garbage(allocation, gc_reason);
            // As long as we are at or above the heap limit, we definitely need another
            // GC.
            if self.heap_for_allocation(allocation).reached_heap_limit() {
                continue;
            }
            if allocate.call() {
                return true;
            }
        }
        false
    }
}
