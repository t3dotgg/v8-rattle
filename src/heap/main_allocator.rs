// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/main-allocator-inl.h, src/heap/main-allocator.cc, src/heap/main-allocator.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{
    OptionalAllocationCounter, OptionalLinearAreaOriginalData, OptionalMoveBaseVMStateGC, OptionalMutexGuard,
    __optional_destruct_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::utility::{make_pair_3, pair};
use crate::opaque::IsNewGenerationTag;
use crate::src::base::build_config::REGULAR_PAGE_SIZE;
use crate::src::base::logging::{check, check_le, check_not_null, cmp_lt_impl, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize, StrongAlias, eq};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, CODE_ALIGNMENT, DOUBLE_ALIGNMENT_MASK, DOUBLE_SIZE,
    GarbageCollector, TAGGED_SIZE, ThreadKind,
};
use crate::src::copies::base::macros::round_down_with_isize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::gc_tracer::GCTracerScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{ConcurrentAllocationMutex, PagedSpaceBase};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::heap::sweeper::SweepingMode;
use crate::src::objects::heap_object::HeapObject;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_usize_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorPolicy {
    pub vptr: Ptr<rt::Table>,
    pub allocator: Ptr<MainAllocator>,
}

impl AllocatorPolicy {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AllocatorPolicyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Sets up a linear allocation area that fits the given number of bytes.
    /// Returns false if there is not enough space and the caller has to retry
    /// after collecting garbage.
    /// Writes to `max_aligned_size` the actual number of bytes used for checking
    /// that there is enough space.
    #[inline(always)]
    pub unsafe fn ensure_allocation(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        ((*self.p().cast::<Ptr<AllocatorPolicyVtable>>()).ensure_allocation)(
            self.p().raw(),
            size_in_bytes,
            alignment as u8,
            origin as i32,
        )
    }

    #[inline(always)]
    pub unsafe fn free_linear_allocation_area(&self) {
        ((*self.p().cast::<Ptr<AllocatorPolicyVtable>>()).free_linear_allocation_area)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_supports_extending_lab(&self) -> bool {
        ((*self.p().cast::<Ptr<AllocatorPolicyVtable>>()).supports_extending_lab)(self.p().raw())
    }

    #[inline]
    pub unsafe fn supports_extending_lab(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorPolicyVtable {
    pub destroy: unsafe fn(*mut AllocatorPolicy),
    pub delete: unsafe fn(*mut AllocatorPolicy),
    pub ensure_allocation: unsafe fn(*mut AllocatorPolicy, i32, u8, i32) -> bool,
    pub free_linear_allocation_area: unsafe fn(*mut AllocatorPolicy),
    pub supports_extending_lab: unsafe fn(*const AllocatorPolicy) -> bool,
}

pub static ALLOCATOR_POLICY_VTABLE: rt::Const<(rt::VTable<AllocatorPolicyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AllocatorPolicyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        ensure_allocation: |p0, p1, p2, p3| rt::pure_virtual(),
        free_linear_allocation_area: |p0| rt::pure_virtual(),
        supports_extending_lab: |p0| unsafe { (*p0).supports_extending_lab() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: Ptr<SemiSpaceNewSpace>,
}

rt::derives!(SemiSpaceNewSpaceAllocatorPolicy, base: AllocatorPolicy);

impl SemiSpaceNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn destroy(&self) { AllocatorPolicy::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, space: Ptr<SemiSpaceNewSpace>, allocator: Ptr<MainAllocator>) {
        AllocatorPolicy::construct(self, allocator);
        self.m().vptr = Ptr::new(rt::table!(SEMI_SPACE_NEW_SPACE_ALLOCATOR_POLICY_VTABLE));
        self.m().space = space;
    }

    pub const LAB_SIZE_IN_GC: i32 = 32 * KB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceAllocatorPolicyVtable {
    pub destroy: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub ensure_allocation: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy, i32, u8, i32) -> bool,
    pub free_linear_allocation_area: unsafe fn(*mut SemiSpaceNewSpaceAllocatorPolicy),
    pub supports_extending_lab: unsafe fn(*const SemiSpaceNewSpaceAllocatorPolicy) -> bool,
}

pub static SEMI_SPACE_NEW_SPACE_ALLOCATOR_POLICY_VTABLE: rt::Const<(
    rt::VTable<SemiSpaceNewSpaceAllocatorPolicyVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SemiSpaceNewSpaceAllocatorPolicyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        ensure_allocation: |p0, p1, p2, p3| unsafe {
            (*p0).ensure_allocation(p1, AllocationAlignment::from_raw(p2), AllocationOrigin::from_raw(p3))
        },
        free_linear_allocation_area: |p0| unsafe { (*p0).free_linear_allocation_area() },
        supports_extending_lab: |p0| unsafe { Ptr::new(p0 as *mut AllocatorPolicy).supports_extending_lab() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: Ptr<PagedSpaceBase>,
}

rt::derives!(PagedSpaceAllocatorPolicy, base: AllocatorPolicy);

impl PagedSpaceAllocatorPolicy {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PagedSpaceAllocatorPolicyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { AllocatorPolicy::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, space: Ptr<PagedSpaceBase>, allocator: Ptr<MainAllocator>) {
        AllocatorPolicy::construct(self, allocator);
        self.m().vptr = Ptr::new(rt::table!(PAGED_SPACE_ALLOCATOR_POLICY_VTABLE));
        self.m().space = space;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceAllocatorPolicyVtable {
    pub destroy: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub ensure_allocation: unsafe fn(*mut PagedSpaceAllocatorPolicy, i32, u8, i32) -> bool,
    pub free_linear_allocation_area: unsafe fn(*mut PagedSpaceAllocatorPolicy),
    pub supports_extending_lab: unsafe fn(*const PagedSpaceAllocatorPolicy) -> bool,
}

pub static PAGED_SPACE_ALLOCATOR_POLICY_VTABLE: rt::Const<(rt::VTable<PagedSpaceAllocatorPolicyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PagedSpaceAllocatorPolicyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            ensure_allocation: |p0, p1, p2, p3| unsafe {
                (*p0).ensure_allocation(p1, AllocationAlignment::from_raw(p2), AllocationOrigin::from_raw(p3))
            },
            free_linear_allocation_area: |p0| unsafe { (*p0).free_linear_allocation_area() },
            supports_extending_lab: |p0| unsafe { Ptr::new(p0 as *mut AllocatorPolicy).supports_extending_lab() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: Ptr<PagedNewSpace>,
    pub paged_space_allocator_policy: unique_ptr<PagedSpaceAllocatorPolicy, default_delete<PagedSpaceAllocatorPolicy>>,
}

rt::derives!(PagedNewSpaceAllocatorPolicy, base: AllocatorPolicy);

impl PagedNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.paged_space_allocator_policy.destroy::<(), (), (), ()>();
        AllocatorPolicy::destroy(self);
    }

    #[inline]
    pub unsafe fn supports_extending_lab(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceAllocatorPolicyVtable {
    pub destroy: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub delete: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub ensure_allocation: unsafe fn(*mut PagedNewSpaceAllocatorPolicy, i32, u8, i32) -> bool,
    pub free_linear_allocation_area: unsafe fn(*mut PagedNewSpaceAllocatorPolicy),
    pub supports_extending_lab: unsafe fn(*const PagedNewSpaceAllocatorPolicy) -> bool,
}

pub static PAGED_NEW_SPACE_ALLOCATOR_POLICY_VTABLE: rt::Const<(rt::VTable<PagedNewSpaceAllocatorPolicyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PagedNewSpaceAllocatorPolicyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            ensure_allocation: |p0, p1, p2, p3| unsafe {
                (*p0).ensure_allocation(p1, AllocationAlignment::from_raw(p2), AllocationOrigin::from_raw(p3))
            },
            free_linear_allocation_area: |p0| unsafe { (*p0).free_linear_allocation_area() },
            supports_extending_lab: |p0| unsafe { (*p0).supports_extending_lab() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearAreaOriginalData {
    /// The top and the limit at the time of setting the linear allocation area.
    /// These values can be accessed by background tasks. Protected by mutex.
    pub original_top: usize,
    pub original_limit: usize,
    /// Protects original_top and original_limit.
    pub mutex: Mutex,
}

impl LinearAreaOriginalData {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().original_top = 0;
        self.m().original_limit = 0;
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainAllocator {
    /// The current main or background thread's LocalHeap. nullptr for GC threads.
    pub local_heap: Ptr<LocalHeap>,
    pub isolate_heap: Ptr<Heap>,
    pub space: Ptr<SpaceWithLinearArea>,
    pub allocation_counter: OptionalAllocationCounter,
    pub allocation_info: Ptr<LinearAllocationArea>,
    /// This memory is used if no LinearAllocationArea& is passed in as argument.
    pub owned_allocation_info: LinearAllocationArea,
    /// Some spaces support "extending" of LABs (see supports_extending_lab()).
    /// This helps to avoid fragmentation on pages due to LAB allocation. It is
    /// also a fast path for allocation that avoids free list allocation.
    pub extended_limit: usize,
    pub linear_area_original_data: OptionalLinearAreaOriginalData,
    pub allocator_policy: unique_ptr<AllocatorPolicy, default_delete<AllocatorPolicy>>,
    pub supports_extending_lab: bool,
    pub black_allocation: BlackAllocation,
    pub young_pending_allocations: Ptr<YoungPendingAllocations>,
}

impl MainAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocator_policy.destroy::<(), (), (), ()>();
        self.linear_area_original_data.destroy();
        self.allocation_counter.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InGCTag {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlackAllocation {
    AlwaysEnabled,
    AlwaysDisabled,
    EnabledOnMarking,
}

impl MainAllocator {
    pub const IN_GC: InGCTag = InGCTag { _empty: 0 };
}

pub static IN_GC_STATIC: rt::Const<InGCTag> = rt::Const::new(MainAllocator::IN_GC);

impl MainAllocator {
    pub const NEW_GENERATION: StrongAlias<IsNewGenerationTag, bool> =
        StrongAlias::<IsNewGenerationTag, bool> { value: true, _of: PhantomData };
}

pub static NEW_GENERATION_STATIC: rt::Const<StrongAlias<IsNewGenerationTag, bool>> =
    rt::Const::new(MainAllocator::NEW_GENERATION);

impl MainAllocator {
    pub const OLD_GENERATION: StrongAlias<IsNewGenerationTag, bool> =
        StrongAlias::<IsNewGenerationTag, bool> { value: false, _of: PhantomData };
}

pub static OLD_GENERATION_STATIC: rt::Const<StrongAlias<IsNewGenerationTag, bool>> =
    rt::Const::new(MainAllocator::OLD_GENERATION);

impl MainAllocator {
    #[inline]
    pub unsafe fn top(&self) -> usize { self.allocation_info.top() }

    #[inline]
    pub unsafe fn limit(&self) -> usize { self.allocation_info.limit() }

    #[inline]
    pub unsafe fn allocation_info(&self) -> Ptr<LinearAllocationArea> { self.allocation_info }

    #[inline]
    pub unsafe fn allocation_counter_mut(&self) -> Ptr<AllocationCounter> { self.allocation_counter.value_mut_2() }

    #[inline]
    pub unsafe fn allocation_counter(&self) -> Ptr<AllocationCounter> {
        self.allocation_counter.value_allocation_counter()
    }

    /// Checks whether the LAB is currently in use.
    #[inline(always)]
    pub unsafe fn is_lab_valid(&self) -> bool { self.allocation_info.top() != NULL_ADDRESS }

    #[inline]
    pub unsafe fn linear_area_original_data(&self) -> Ptr<LinearAreaOriginalData> {
        self.linear_area_original_data.value_mut()
    }

    #[inline]
    pub unsafe fn supports_allocation_observer(&self) -> bool {
        __optional_storage_base::<AllocationCounter, __optional_destruct_base<AllocationCounter>>::has_value(
            &self.allocation_counter.base,
        )
    }

    #[inline]
    pub unsafe fn supports_pending_allocation(&self) -> bool {
        __optional_storage_base::<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>::has_value(
            &self.linear_area_original_data.base,
        )
    }

    /// Returns true when this LAB is used during GC.
    #[inline]
    pub unsafe fn in_gc(&self) -> bool { self.local_heap.is_null() }

    #[inline]
    pub unsafe fn extended_limit(&self) -> usize { self.extended_limit }

    #[inline]
    pub unsafe fn supports_extending_lab(&self) -> bool { self.supports_extending_lab }

    #[inline]
    pub unsafe fn local_heap(&self) -> Ptr<LocalHeap> { self.local_heap }

    /// The heap for the current thread (respectively LocalHeap). See comment for
    /// `space_heap()` as well.
    #[inline]
    pub unsafe fn isolate_heap(&self) -> Ptr<Heap> { self.isolate_heap }
}

impl rt::Destroy for MainAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MainAllocator) { MainAllocator::destroy(&*this) }
}

impl MainAllocator {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn allocate_raw(
        &self,
        mut size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
        hint: AllocationHint,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        rt::dcheck!(self.in_gc() == matches!(origin, AllocationOrigin::GC));
        rt::dcheck!(self.in_gc() == self.isolate_heap().is_in_gc());
        let result: AllocationResult = if !matches!(alignment, AllocationAlignment::TaggedAligned) {
            self.allocate_fast_aligned(size_in_bytes, Ptr::null(), alignment, origin)
        } else {
            self.allocate_fast_unaligned(size_in_bytes, origin)
        };
        if result.is_failure() {
            return self.allocate_raw_slow(size_in_bytes, alignment, origin);
        }
        result
    }

    /// Allocates an object from the linear allocation area. Assumes that the
    /// linear allocation area is large enough to fit the object.
    #[inline(always)]
    pub unsafe fn allocate_fast_unaligned(
        &self,
        mut size_in_bytes: SafeHeapObjectSize,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        if !self.allocation_info().can_increment_top(*size_in_bytes.value_mut() as usize) {
            return AllocationResult::failure();
        }
        let obj = HeapObject::from_address(self.allocation_info().increment_top(*size_in_bytes.value_mut() as usize));
        // DCHECK_IMPLIES(black_allocation == BlackAllocation::AlwaysEnabled,
        //     space_heap()->marking_state()->is_marked(obj));
        AllocationResult::from_object(obj)
    }

    /// Tries to allocate an aligned object from the linear allocation area.
    /// Returns nullptr if the linear allocation area does not fit the object.
    /// Otherwise, returns the object pointer and writes the allocation size
    /// (object size + alignment filler size) to the result_aligned_size_in_bytes.
    #[inline(always)]
    pub unsafe fn allocate_fast_aligned(
        &self,
        size_in_bytes: SafeHeapObjectSize,
        result_aligned_size_in_bytes: Ptr<SafeHeapObjectSize>,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let top = self.allocation_info().top();
        let filler_size = Self::get_fill_to_align(top, alignment);
        let aligned_size_in_bytes =
            SafeHeapObjectSize::new((*size_in_bytes.value_mut()).wrapping_add(filler_size as u32));
        if !self.allocation_info().can_increment_top(*aligned_size_in_bytes.value_mut() as usize) {
            return AllocationResult::failure();
        }
        let mut obj =
            HeapObject::from_address(self.allocation_info().increment_top(*aligned_size_in_bytes.value_mut() as usize));
        if !result_aligned_size_in_bytes.is_null() {
            *result_aligned_size_in_bytes.m() = aligned_size_in_bytes;
        }
        if filler_size > 0 {
            obj = self.space_heap().precede_with_filler(obj, filler_size);
        }
        // DCHECK_IMPLIES(black_allocation == BlackAllocation::AlwaysEnabled,
        //     space_heap()->marking_state()->is_marked(obj));
        AllocationResult::from_object(obj)
    }

    #[inline(always)]
    pub unsafe fn try_free_last(&self, object_address: usize, object_size: i32) -> bool {
        if self.top() != NULL_ADDRESS {
            return self.allocation_info().decrement_top_if_adjacent(object_address, object_size as usize);
        }
        false
    }

    /// Calculates the actual amount of filler required for a given address at the
    /// given alignment.
    #[inline(always)]
    pub unsafe fn get_fill_to_align(address: usize, alignment: AllocationAlignment) -> i32 {
        if matches!(alignment, AllocationAlignment::DoubleAligned) && (address & DOUBLE_ALIGNMENT_MASK as usize) != 0 {
            return TAGGED_SIZE;
        }
        if matches!(alignment, AllocationAlignment::DoubleUnaligned) && (address & DOUBLE_ALIGNMENT_MASK as usize) == 0
        {
            return DOUBLE_SIZE - TAGGED_SIZE;
        }
        0
    }

    #[inline]
    pub unsafe fn compute_black_allocation(
        is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
    ) -> BlackAllocation {
        if eq(is_new_generation, Self::NEW_GENERATION) {
            return BlackAllocation::AlwaysDisabled;
        }
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // Allocate black on all non-young spaces.
            return BlackAllocation::AlwaysEnabled;
        }
        BlackAllocation::EnabledOnMarking
    }

    pub unsafe fn construct_with_local_heap(
        &self,
        local_heap: Ptr<LocalHeap>,
        space: Ptr<SpaceWithLinearArea>,
        is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
        allocation_info: Ptr<LinearAllocationArea>,
    ) {
        self.m().local_heap = local_heap;
        self.m().isolate_heap = local_heap.heap();
        self.m().space = space;
        self.m().allocation_counter = OptionalAllocationCounter::new();
        self.m().allocation_info =
            if !allocation_info.is_null() { allocation_info } else { self.owned_allocation_info.p() };
        self.m().owned_allocation_info = LinearAllocationArea::new();
        self.m().extended_limit = NULL_ADDRESS;
        self.m().linear_area_original_data = OptionalLinearAreaOriginalData::new();
        self.m().allocator_policy = unique_ptr::<AllocatorPolicy, default_delete<AllocatorPolicy>>::with_ptr(
            space.create_allocator_policy(self.p()),
        );
        self.m().supports_extending_lab = self.allocator_policy.dyn_supports_extending_lab();
        self.m().black_allocation = Self::compute_black_allocation(is_new_generation);
        self.m().young_pending_allocations = if matches!(space.identity(), AllocationSpace::NEW_SPACE) {
            self.isolate_heap.young_pending_allocations()
        } else {
            Ptr::null()
        };
        check_not_null!(self.local_heap, c"(local_heap_) != nullptr");
        if self.local_heap.is_main_thread() {
            self.allocation_counter.emplace_0_2();
            if !matches!(self.space.identity(), AllocationSpace::NEW_SPACE) {
                self.linear_area_original_data.emplace_0();
            }
        }
    }

    pub unsafe fn construct(&self, heap: Ptr<Heap>, space: Ptr<SpaceWithLinearArea>, p3: InGCTag) {
        self.m().local_heap = Ptr::null();
        self.m().isolate_heap = heap;
        self.m().space = space;
        self.m().allocation_counter = OptionalAllocationCounter::new();
        self.m().allocation_info = self.owned_allocation_info.p();
        self.m().owned_allocation_info = LinearAllocationArea::new();
        self.m().extended_limit = NULL_ADDRESS;
        self.m().linear_area_original_data = OptionalLinearAreaOriginalData::new();
        self.m().allocator_policy = unique_ptr::<AllocatorPolicy, default_delete<AllocatorPolicy>>::with_ptr(
            space.create_allocator_policy(self.p()),
        );
        self.m().supports_extending_lab = false;
        self.m().black_allocation = BlackAllocation::AlwaysDisabled;
        self.m().young_pending_allocations = Ptr::null();
        // DCHECK(!allocation_counter.has_value());
        // DCHECK(!linear_area_original_data.has_value());
    }

    pub unsafe fn align_top_for_testing(&self, alignment: AllocationAlignment, offset: i32) -> usize {
        rt::dcheck!(self.top() != 0);
        let filler_size = Self::get_fill_to_align(self.top(), alignment);
        if filler_size.wrapping_add(offset) != 0 {
            self.space_heap().create_filler_object_at(
                self.top(),
                filler_size.wrapping_add(offset),
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            self.allocation_info().increment_top(filler_size.wrapping_add(offset) as usize);
        }
        self.top()
    }

    pub unsafe fn allocate_raw_force_alignment_for_testing(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let safe_size_in_bytes = SafeHeapObjectSize::new(size_in_bytes as u32);
        let result = self.allocate_fast_aligned(safe_size_in_bytes, Ptr::null(), alignment, origin);
        if result.is_failure() { self.allocate_raw_slow(safe_size_in_bytes, alignment, origin) } else { result }
    }

    pub unsafe fn is_black_allocation_enabled(&self) -> bool {
        if matches!(self.black_allocation, BlackAllocation::AlwaysDisabled) {
            return false;
        }
        if matches!(self.black_allocation, BlackAllocation::AlwaysEnabled) {
            return true;
        }
        rt::dcheck!(matches!(self.black_allocation, BlackAllocation::EnabledOnMarking));
        self.space_heap().incremental_marking().black_allocation()
    }

    pub unsafe fn add_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        // Adding an allocation observer may decrease the inline allocation limit, so
        // we check here that we don't have an existing LAB.
        check!(!self.allocation_counter_mut().is_step_in_progress(), c"!allocation_counter().IsStepInProgress()");
        rt::dcheck!(!self.is_lab_valid());
        self.allocation_counter_mut().add_allocation_observer(observer);
    }

    pub unsafe fn remove_allocation_observer(&self, observer: Ptr<AllocationObserver>) {
        // AllocationObserver can remove themselves. So we can't CHECK here that no
        // allocation step is in progress. It is also okay if there are existing LABs
        // because removing an allocation observer can only increase the distance to
        // the next step.
        self.allocation_counter_mut().remove_allocation_observer(observer);
    }

    // DCHECK(!is_lab_valid());
    pub unsafe fn pause_allocation_observers(&self) {}

    // DCHECK(!is_lab_valid());
    pub unsafe fn resume_allocation_observers(&self) {}

    pub unsafe fn advance_allocation_observers(&self) {
        if self.supports_allocation_observer()
            && self.allocation_info().top() != 0
            && self.allocation_info().start() != self.allocation_info().top()
        {
            if self.isolate_heap().is_allocation_observer_active() {
                self.allocation_counter_mut().advance_allocation_observers(
                    self.allocation_info().top().wrapping_sub(self.allocation_info().start()),
                );
            }
            self.mark_lab_start_initialized();
        }
    }

    pub unsafe fn mark_lab_start_initialized(&self) { self.allocation_info().reset_start(); }

    /// Perform an allocation step when the step is reached. size_in_bytes is the
    /// actual size needed for the object (required for invoke_allocation_observers).
    /// aligned_size_in_bytes is the size of the object including the filler right
    /// before it to reach the right alignment (required to DCHECK the start of the
    /// object). allocation_size is the size of the actual allocation which needs to
    /// be used for the accounting. It can be different from aligned_size_in_bytes in
    /// PagedSpace::allocate_raw_aligned, where we have to overallocate in order to be
    /// able to align the allocation afterwards.
    pub unsafe fn invoke_allocation_observers(
        &self,
        soon_object: usize,
        size_in_bytes: usize,
        aligned_size_in_bytes: usize,
        allocation_size: usize,
    ) {
        rt::dcheck!(size_in_bytes <= aligned_size_in_bytes);
        rt::dcheck!(aligned_size_in_bytes <= allocation_size);
        rt::dcheck!(size_in_bytes == aligned_size_in_bytes || aligned_size_in_bytes == allocation_size);
        if !self.supports_allocation_observer() || !self.isolate_heap().is_allocation_observer_active() {
            return;
        }
        if allocation_size >= self.allocation_counter_mut().next_bytes() {
            // Only the first object in a LAB should reach the next step.
            rt::dcheck!(
                soon_object
                    == self.allocation_info().start().wrapping_add(aligned_size_in_bytes).wrapping_sub(size_in_bytes)
            );
            // Right now the LAB only contains that one object.
            rt::dcheck!(
                self.allocation_info().top().wrapping_add(allocation_size).wrapping_sub(aligned_size_in_bytes)
                    == self.allocation_info().limit()
            );
            // Ensure that there is a valid object
            self.space_heap().create_filler_object_at(
                soon_object,
                size_in_bytes as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            // Run AllocationObserver::step through the AllocationCounter.
            self.allocation_counter_mut().invoke_allocation_observers(soon_object, size_in_bytes, allocation_size);
            // Ensure that start/top/limit didn't change.
            // DCHECK_EQ(saved_allocation_info.start(), allocation_info().start());
            // DCHECK_EQ(saved_allocation_info.top(), allocation_info().top());
            // DCHECK_EQ(saved_allocation_info.limit(), allocation_info().limit());
        }
        rt::dcheck!(
            self.allocation_info().limit().wrapping_sub(self.allocation_info().start())
                < self.allocation_counter_mut().next_bytes()
        );
    }

    /// Slow path of allocation function
    #[inline(never)]
    pub unsafe fn allocate_raw_slow(
        &self,
        size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        if !self.ensure_allocation(size_in_bytes, alignment, origin) {
            return AllocationResult::failure();
        }
        let max_aligned_size = SafeHeapObjectSize::new(
            (*size_in_bytes.value_mut()).wrapping_add(Self::get_maximum_fill_to_align(alignment) as u32),
        );
        let mut aligned_size_in_bytes = rt::room!(SafeHeapObjectSize);
        let result = self.allocate_fast_aligned(size_in_bytes, aligned_size_in_bytes.p(), alignment, origin);
        // DCHECK_GE(max_aligned_size, aligned_size_in_bytes);
        rt::dcheck!(!result.is_failure());
        self.invoke_allocation_observers(
            result.to_address(),
            *size_in_bytes.value_mut() as usize,
            *aligned_size_in_bytes.value_mut() as usize,
            *max_aligned_size.value_mut() as usize,
        );
        result
    }

    pub unsafe fn make_linear_allocation_area_iterable(&self) {
        if !self.is_lab_valid() {
            return;
        }
        let current_top = self.top();
        let current_limit = self.limit();
        if current_top != current_limit {
            self.space_heap().create_filler_object_at(
                current_top,
                current_limit.wrapping_sub(current_top) as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
        }
    }

    pub unsafe fn mark_linear_allocation_area_black(&self) {
        rt::dcheck!(self.is_black_allocation_enabled());
        let current_top = self.top();
        let current_limit = self.limit();
        if current_top != NULL_ADDRESS && current_top != current_limit {
            NormalPage::from_allocation_area_address(current_top).create_black_area(current_top, current_limit);
        }
    }

    pub unsafe fn unmark_linear_allocation_area(&self) {
        let current_top = self.top();
        let current_limit = self.limit();
        if current_top != NULL_ADDRESS && current_top != current_limit {
            NormalPage::from_allocation_area_address(current_top).destroy_black_area(current_top, current_limit);
        }
    }

    pub unsafe fn free_linear_allocation_area_and_reset_free_list(&self) {
        self.free_linear_allocation_area();
        let main_space = self.space_heap().paged_space(self.identity() as i32).cast::<PagedSpaceBase>();
        main_space.reset_free_list();
    }

    pub unsafe fn move_original_top_forward(&self) {
        if self.supports_pending_allocation() {
            self.linear_area_original_data().set_top_and_limit(self.top(), self.extended_limit());
        }
        if !self.young_pending_allocations.is_null() {
            self.young_pending_allocations.update_lab(self.top(), self.extended_limit());
        }
    }

    pub unsafe fn reset_lab(&self, start: usize, end: usize, extended_end: usize) {
        rt::dcheck!(start <= end);
        rt::dcheck!(end <= extended_end);
        rt::dcheck!(!!self.supports_extending_lab() || end == extended_end);
        if self.is_lab_valid() {
            BasePage::update_high_water_mark(self.top());
        }
        // This is going to overestimate a bit of the total allocated bytes, since the
        // LAB was not used yet. However the leftover compared to the LAB itself is
        // quite small, so it seems tolerable.
        if !self.local_heap.is_null() {
            self.local_heap.heap().add_total_allocated_bytes(end.wrapping_sub(start));
        }
        self.allocation_info().reset(start, end);
        self.m().extended_limit = extended_end;
        if self.supports_pending_allocation() {
            self.linear_area_original_data().set_top_and_limit(start, extended_end);
        }
        if !self.young_pending_allocations.is_null() {
            rt::dcheck!(!self.supports_pending_allocation());
            self.young_pending_allocations.update_lab(start, extended_end);
        }
    }

    pub unsafe fn is_pending_allocation(&self, object_address: usize) -> bool {
        rt::dcheck!(self.supports_pending_allocation());
        let pair { first: top, second: limit } = self.linear_area_original_data().get_top_and_limit();
        top != 0 && top <= object_address && object_address < limit
    }

    pub unsafe fn ensure_allocation(
        &self,
        size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        let _cmp = cmp_lt_impl(*size_in_bytes.value_mut(), REGULAR_PAGE_SIZE);
        rt::check!(_cmp, v8_fatal, c"size_in_bytes.value() < kRegularPageSize");
        rt::scoped!(
            optional<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>,
            vmstate = optional::<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>::new()
        );
        if self.is_main_thread() {
            vmstate.emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut self.isolate_heap().isolate()));
        }
        self.allocator_policy.ensure_allocation(*size_in_bytes.value_mut() as i32, alignment, origin)
    }

    pub unsafe fn free_linear_allocation_area(&self) {
        if !self.is_lab_valid() {
            return;
        }
        BasePage::update_high_water_mark(self.top());
        self.allocator_policy.free_linear_allocation_area();
        if !self.young_pending_allocations.is_null() {
            self.young_pending_allocations.remove_lab();
        }
    }

    pub unsafe fn extend_lab(&self, limit: usize) {
        rt::dcheck!(self.supports_extending_lab());
        rt::dcheck!(limit <= self.extended_limit());
        self.allocation_info().set_limit(limit);
    }

    /// When allocation observers are active we may use a lower limit to allow the
    /// observers to 'interrupt' earlier than the natural limit. Given a linear
    /// area bounded by [start, end), this function computes the limit to use to
    /// allow proper observation based on existing observers. min_size specifies
    /// the minimum size that the limited area should have.
    pub unsafe fn compute_limit(&self, start: usize, end: usize, min_size: usize) -> usize {
        rt::dcheck!(end.wrapping_sub(start) >= min_size);
        // Use the full LAB when allocation observers aren't enabled.
        if !self.supports_allocation_observer() {
            return end;
        }
        // LABs with allocation observers are only used outside GC and on the main
        // thread.
        rt::dcheck!(!self.isolate_heap().is_in_gc());
        rt::dcheck!(self.is_main_thread());
        if !self.isolate_heap().is_inline_allocation_enabled() {
            // LABs are disabled, so we fit the requested area exactly.
            return start.wrapping_add(min_size);
        }
        // When LABs are enabled, pick the largest possible LAB size by default.
        let mut step_size = end.wrapping_sub(start);
        if self.isolate_heap().is_allocation_observer_active() {
            // Ensure there are no unaccounted allocations.
            // DCHECK_EQ(allocation_info().start(), allocation_info().top());
            let step = self.allocation_counter().next_bytes();
            rt::dcheck!(step != 0);
            // Generated code may allocate inline from the linear allocation area. To
            // make sure we can observe these allocations, we use a lower limit.
            let rounded_step =
                round_down_with_isize_i32(step.wrapping_sub(1) as i32, self.object_alignment() as isize) as usize;
            step_size = step_size.min(rounded_step);
        }
        if V8_FLAGS.stress_marking.to_value() != 0 {
            step_size = step_size.min(64);
        }
        rt::dcheck!(start.wrapping_add(step_size) <= end);
        start.wrapping_add(step_size.max(min_size))
    }

    pub unsafe fn ensure_allocation_for_testing(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        self.ensure_allocation(SafeHeapObjectSize::new(size_in_bytes as u32), alignment, origin)
    }

    pub unsafe fn object_alignment(&self) -> i32 {
        if matches!(self.identity(), AllocationSpace::CODE_SPACE) { CODE_ALIGNMENT as i32 } else { TAGGED_SIZE }
    }

    pub unsafe fn get_maximum_fill_to_align(alignment: AllocationAlignment) -> i32 {
        match alignment {
            AllocationAlignment::TaggedAligned => 0,
            AllocationAlignment::DoubleAligned | AllocationAlignment::DoubleUnaligned => DOUBLE_SIZE - TAGGED_SIZE,
        }
    }

    pub unsafe fn identity(&self) -> AllocationSpace { self.space.identity() }

    pub unsafe fn is_main_thread(&self) -> bool { !self.in_gc() && self.local_heap().is_main_thread() }

    /// Returns true when this LAB is used during GC and the space is in the heap
    /// that is currently collected. This is needed because a GC can directly
    /// promote new space objects into shared space (which might not be currently
    /// collected in worker isolates).
    pub unsafe fn in_gc_for_space(&self) -> bool { self.in_gc() && self.isolate_heap() == self.space_heap() }

    pub unsafe fn space_heap(&self) -> Ptr<Heap> { self.space.heap() }
}

impl AllocatorPolicy {
    pub unsafe fn construct(&self, allocator: Ptr<MainAllocator>) {
        self.m().vptr = Ptr::new(rt::table!(ALLOCATOR_POLICY_VTABLE));
        self.m().allocator = allocator;
    }

    pub unsafe fn space_heap(&self) -> Ptr<Heap> { self.allocator.space_heap() }

    pub unsafe fn isolate_heap(&self) -> Ptr<Heap> { self.allocator.isolate_heap() }
}

impl SemiSpaceNewSpaceAllocatorPolicy {
    pub unsafe fn ensure_allocation(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        if self.allocator.in_gc() {
            guard.emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut self.space.mutex()));
        }
        self.free_linear_allocation_area_unsynchronized();
        let allocation_result = self.space.allocate(size_in_bytes, alignment);
        if !allocation_result.to_bool() {
            if !self.space.reached_target_capacity() {
                // If allocation failed even though we have not even grown the space to
                // its target capacity yet, we can bail out early.
                return false;
            }
            if !self.space.heap().should_expand_young_generation_on_slow_allocation(NormalPage::PAGE_SIZE as usize) {
                return false;
            }
            allocation_result
                .assign_move(Ptr::to(&mut self.space.allocate_on_new_page_beyond_capacity(size_in_bytes, alignment)));
            if !allocation_result.to_bool() {
                return false;
            }
        }
        let start = allocation_result.arrow_mut().first;
        let end = allocation_result.arrow_mut().second;
        let filler_size = MainAllocator::get_fill_to_align(start, alignment);
        let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
        rt::dcheck!(start.wrapping_add(aligned_size_in_bytes as usize) <= end);
        let limit: usize = if self.allocator.in_gc() {
            // During GC we allow multiple LABs in new space and since Allocate() above
            // returns the whole remaining page by default, we limit the size of the LAB
            // here.
            let used = aligned_size_in_bytes.max(Self::LAB_SIZE_IN_GC) as usize;
            end.min(start.wrapping_add(used))
        } else {
            self.allocator.compute_limit(start, end, aligned_size_in_bytes as usize)
        };
        check_le!(limit, end, c"limit <= end");
        if limit != end {
            self.space.free(limit, end);
        }
        self.allocator.reset_lab(start, limit, limit);
        self.space.to_space_mut().add_range_to_active_system_pages(self.allocator.top(), self.allocator.limit());
        true
    }

    pub unsafe fn free_linear_allocation_area(&self) {
        if !self.allocator.is_lab_valid() {
            return;
        }
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        if self.allocator.in_gc() {
            guard.emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut self.space.mutex()));
        }
        self.free_linear_allocation_area_unsynchronized();
    }

    pub unsafe fn free_linear_allocation_area_unsynchronized(&self) {
        if !self.allocator.is_lab_valid() {
            return;
        }
        let current_top = self.allocator.top();
        let current_limit = self.allocator.limit();
        self.allocator.advance_allocation_observers();
        self.allocator.reset_lab(NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
        self.space.free(current_top, current_limit);
    }
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn construct(&self, space: Ptr<PagedNewSpace>, allocator: Ptr<MainAllocator>) {
        AllocatorPolicy::construct(self, allocator);
        self.m().vptr = Ptr::new(rt::table!(PAGED_NEW_SPACE_ALLOCATOR_POLICY_VTABLE));
        self.m().space = space;
        let p = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()).cast::<PagedSpaceAllocatorPolicy>();
        p.construct(space.paged_space_mut().cast(), allocator);
        self.m().paged_space_allocator_policy =
            unique_ptr::<PagedSpaceAllocatorPolicy, default_delete<PagedSpaceAllocatorPolicy>>::with_ptr(p);
    }

    pub unsafe fn ensure_allocation(
        &self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if !self.space.paged_space_mut().last_lab_page.is_null() {
            self.space
                .paged_space_mut()
                .last_lab_page
                .decrease_allocated_lab_size(self.allocator.limit().wrapping_sub(self.allocator.top()));
            self.allocator.extend_lab(self.allocator.top());
            // No need to write a filler to the remaining lab because it will either be
            // reallocated if the lab can be extended or freed otherwise.
        }
        if !self.paged_space_allocator_policy.ensure_allocation(size_in_bytes, alignment, origin) {
            if !self.try_allocate_page(size_in_bytes, origin) {
                if !self.wait_for_sweeping_for_allocation(size_in_bytes, origin) {
                    return false;
                }
            }
        }
        self.space.paged_space_mut().m().last_lab_page = NormalPage::from_allocation_area_address(self.allocator.top());
        rt::dcheck!(!self.space.paged_space_mut().last_lab_page.is_null());
        self.space
            .paged_space_mut()
            .last_lab_page
            .increase_allocated_lab_size(self.allocator.limit().wrapping_sub(self.allocator.top()));
        if self.space_heap().incremental_marking().is_minor_marking() {
            self.space_heap()
                .concurrent_marking()
                .reschedule_job_if_needed(GarbageCollector::MINOR_MARK_SWEEPER, TaskPriority::UserVisible);
        }
        true
    }

    pub unsafe fn wait_for_sweeping_for_allocation(&self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        // This method should be called only when there are no more pages for main
        // thread to sweep.
        rt::dcheck!(AllocatorPolicy::space_heap(self).sweeper().is_sweeping_done_for_space(AllocationSpace::NEW_SPACE));
        if !V8_FLAGS.concurrent_sweeping.to_value() || !self.space_heap().sweeping_in_progress() {
            return false;
        }
        let sweeper = self.space_heap().sweeper();
        if !sweeper.are_minor_sweeper_tasks_running()
            && !sweeper.should_refill_freelist_for_space(AllocationSpace::NEW_SPACE)
        {
            // All pages are already swept and relinked to the free list
            return false;
        }
        // When getting here we know that any unswept new space page is currently
        // being handled by a concurrent sweeping thread. Rather than try to cancel
        // tasks and restart them, we wait "per page". This should be faster.
        let begin = self.space.begin_mut();
        let end = self.space.end_mut();
        while begin.ne(end) {
            let p = begin.deref();
            if !p.sweeping_done() {
                sweeper.wait_for_page_to_be_swept(p);
            }
            begin.inc_normal_page();
        }
        self.space.paged_space_mut().refill_free_list();
        rt::dcheck!(!sweeper.should_refill_freelist_for_space(AllocationSpace::NEW_SPACE));
        self.paged_space_allocator_policy.try_allocation_from_free_list(size_in_bytes as usize, origin)
    }
}

pub unsafe fn is_paged_new_space_at_full_capacity(space: Ptr<PagedNewSpace>) -> bool {
    let paged_space = space.paged_space();
    if paged_space.usable_capacity() < paged_space.total_capacity()
        && paged_space.total_capacity().wrapping_sub(paged_space.usable_capacity()) >= NormalPage::PAGE_SIZE as usize
    {
        // Adding another page would exceed the target capacity of the space.
        return false;
    }
    true
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn try_allocate_page(&self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        if is_paged_new_space_at_full_capacity(self.space)
            && !self.space.heap().should_expand_young_generation_on_slow_allocation(NormalPage::PAGE_SIZE as usize)
        {
            return false;
        }
        if !self.space.paged_space_mut().allocate_page() {
            return false;
        }
        self.paged_space_allocator_policy.try_allocation_from_free_list(size_in_bytes as usize, origin)
    }

    pub unsafe fn free_linear_allocation_area(&self) {
        if !self.allocator.is_lab_valid() {
            return;
        }
        NormalPage::from_allocation_area_address(self.allocator.top())
            .decrease_allocated_lab_size(self.allocator.limit().wrapping_sub(self.allocator.top()));
        self.paged_space_allocator_policy.free_linear_allocation_area_unsynchronized();
    }
}

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn ensure_allocation(
        &self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE) {
            rt::dcheck!(self.allocator.is_main_thread());
            self.space_heap().start_minor_ms_concurrent_marking_if_needed();
        }
        if !matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE) && !self.allocator.in_gc() {
            // Start incremental marking before the actual allocation, this allows the
            // allocation function to mark the object black when incremental marking is
            // running.
            self.space_heap().start_incremental_marking_if_allocation_limit_is_reached(
                self.allocator.local_heap(),
                self.space_heap().gc_flags_for_incremental_marking(),
                GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
            );
        }
        // We don't know exactly how much filler we need to align until space is
        // allocated, so assume the worst case.
        size_in_bytes = size_in_bytes.wrapping_add(MainAllocator::get_maximum_fill_to_align(alignment));
        if self.allocator.allocation_info().top().wrapping_add(size_in_bytes as usize)
            <= self.allocator.allocation_info().limit()
        {
            return true;
        }
        self.refill_lab(size_in_bytes, origin)
    }

    pub unsafe fn refill_lab(&self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        // Allocation in this space has failed.
        rt::dcheck!(size_in_bytes >= 0);
        if self.try_extend_lab(size_in_bytes) {
            return true;
        }
        if self.try_allocation_from_free_list(size_in_bytes as usize, origin) {
            return true;
        }
        // Don't steal pages from the shared space of the main isolate if running as a
        // client. The issue is that the concurrent marker may be running on the main
        // isolate and may reach the page and read its flags, which will then end up
        // in a race, when the page of the compaction space will be merged back to the
        // main space. For the same reason, don't take swept pages from the main
        // shared space.
        let running_from_client_isolate_and_allocating_in_shared_space =
            matches!(self.allocator.identity(), AllocationSpace::SHARED_SPACE)
                && !self.isolate_heap().isolate().is_shared_space_isolate();
        if running_from_client_isolate_and_allocating_in_shared_space {
            // Avoid OOM crash in the GC in order to invoke near_heap_limit_callback after
            // GC and give it a chance to increase the heap limit.
            if !self.isolate_heap().force_oom() && self.try_expand_and_allocate(size_in_bytes as usize, origin) {
                return true;
            }
            return false;
        }
        // Sweeping is still in progress. The sweeper doesn't work with black
        // allocated pages, so it's fine for the compaction space to refill the
        // freelist from just swept pages.
        if self.space_heap().sweeping_in_progress() {
            // First try to refill the free-list, concurrent sweeper threads
            // may have freed some objects in the meantime.
            if self.space_heap().sweeper().should_refill_freelist_for_space(self.allocator.identity()) {
                self.space.dyn_refill_free_list();
                // Retry the free list allocation.
                if self.try_allocation_from_free_list(size_in_bytes as usize, origin) {
                    return true;
                }
            }
            if self.contribute_to_sweeping(MAX_PAGES_TO_SWEEP as u32) {
                if self.try_allocation_from_free_list(size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        // If there is not enough memory in the compaction space left, try to steal
        // a page from the corresponding "regular" page space.
        // Don't do this though when black allocated pages are enabled and incremental
        // marking is in progress, because otherwise evacuating into a black allocated
        // page will cause the marker to miss the object.
        let incremental_marking_with_black_allocated_pages_is_running =
            FlagValues::BLACK_ALLOCATED_PAGES.to_value() && self.space_heap().incremental_marking().is_major_marking();
        if !incremental_marking_with_black_allocated_pages_is_running && self.space.is_compaction_space() {
            rt::dcheck!(!matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE));
            let main_space = self.space_heap().paged_space(self.allocator.identity() as i32).cast::<PagedSpaceBase>();
            let page = main_space.remove_page_safe(size_in_bytes, self.space);
            if !page.is_null() {
                // Make sure we don't evacuate into a black allocated page.
                // DCHECK_IMPLIES(v8_flags.black_allocated_pages, !page->is_black_allocated());
                self.space.dyn_add_page(page);
                if self.try_allocation_from_free_list(size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        if !matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE)
            && self.space_heap().should_expand_old_generation_on_slow_allocation(self.allocator.local_heap(), origin)
            && self.space_heap().can_expand_old_generation(self.space.area_size() as usize)
        {
            if self.try_expand_and_allocate(size_in_bytes as usize, origin) {
                return true;
            }
        }
        // Try sweeping all pages.
        if self.contribute_to_sweeping(u32::MAX) {
            if self.try_allocation_from_free_list(size_in_bytes as usize, origin) {
                return true;
            }
        }
        if !matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE)
            && self.allocator.in_gc()
            && !self.space_heap().force_oom()
        {
            // Avoid OOM crash in the GC in order to invoke near_heap_limit_callback after
            // GC and give it a chance to increase the heap limit.
            if self.try_expand_and_allocate(size_in_bytes as usize, origin) {
                return true;
            }
        }
        false
    }
}

pub const MAX_PAGES_TO_SWEEP: i32 = 1;

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn try_expand_and_allocate(&self, size_in_bytes: usize, origin: AllocationOrigin) -> bool {
        // Run in a loop because concurrent threads might allocate from the new free
        // list entries before this thread gets a chance.
        while self.space.try_expand(self.allocator.local_heap(), origin) {
            if self.try_allocation_from_free_list(size_in_bytes, origin) {
                return true;
            }
        }
        false
    }

    /// Returns true if allocation may be possible after sweeping.
    pub unsafe fn contribute_to_sweeping(&self, max_pages: u32) -> bool {
        if !self.space_heap().sweeping_in_progress_for_space(self.allocator.identity()) {
            return false;
        }
        if self.space_heap().sweeper().is_sweeping_done_for_space(self.allocator.identity()) {
            return false;
        }
        let is_main_thread =
            self.allocator.is_main_thread() || (self.allocator.in_gc() && self.isolate_heap().is_main_thread());
        let sweeping_scope_kind: ThreadKind = if is_main_thread { ThreadKind::Main } else { ThreadKind::Background };
        let sweeping_scope_id =
            self.space_heap().sweeper().get_tracing_scope(self.allocator.identity(), is_main_thread);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.isolate_heap().tracer(),
            sweeping_scope_id,
            sweeping_scope_kind,
        ));
        // Cleanup invalidated old-to-new refs for compaction space in the
        // final atomic pause.
        let sweeping_mode: SweepingMode =
            if self.allocator.in_gc_for_space() { SweepingMode::EagerDuringGC } else { SweepingMode::LazyOrConcurrent };
        if !self.space_heap().sweeper().parallel_sweep_space(
            self.allocator.identity(),
            sweeping_mode,
            is_main_thread,
            max_pages,
        ) {
            return false;
        }
        self.space.dyn_refill_free_list();
        true
    }

    pub unsafe fn set_linear_allocation_area(&self, top: usize, limit: usize, end: usize) {
        self.allocator.reset_lab(top, limit, end);
        if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            return;
        }
        if top != NULL_ADDRESS && top != limit {
            let page = NormalPage::from_allocation_area_address(top);
            if self.allocator.is_black_allocation_enabled() {
                page.create_black_area(top, limit);
            }
        }
    }

    pub unsafe fn try_allocation_from_free_list(&self, size_in_bytes: usize, origin: AllocationOrigin) -> bool {
        rt::object!(guard = ConcurrentAllocationMutex::construct(self.space));
        rt::dcheck!(is_aligned_usize_i32(size_in_bytes, TAGGED_SIZE));
        rt::dcheck!(self.allocator.top() <= self.allocator.limit());
        // Don't free list allocate if there is linear space available.
        rt::dcheck!(self.allocator.limit().wrapping_sub(self.allocator.top()) < size_in_bytes);
        let mut new_node_size: usize = 0;
        let new_node = self.space.free_list.allocate(self.space.heap(), size_in_bytes, new_node_size.p(), origin);
        if new_node.base.is_null() {
            return false;
        }
        rt::dcheck!(new_node_size >= size_in_bytes);
        // The old-space-step might have finished sweeping and restarted marking.
        // Verify that it did not turn the page of the new node into an evacuation
        // candidate.
        // DCHECK(!MarkCompactCollector::is_on_evacuation_candidate(new_node));
        // Mark the old linear allocation area with a free space map so it can be
        // skipped when scanning the heap.  This also puts it back in the free list
        // if it is big enough.
        self.free_linear_allocation_area_unsynchronized();
        // Memory in the linear allocation area is counted as allocated.  We may free
        // a little of this again immediately - see below.
        let page = NormalPage::from_heap_object(new_node.base);
        self.space.increase_allocated_bytes(new_node_size, page);
        rt::dcheck!(self.allocator.allocation_info().start() == self.allocator.allocation_info().top());
        let start = new_node.base.address();
        let mut end = new_node.base.address().wrapping_add(new_node_size);
        let limit = self.allocator.compute_limit(start, end, size_in_bytes);
        rt::dcheck!(limit <= end);
        rt::dcheck!(size_in_bytes <= limit.wrapping_sub(start));
        if limit != end {
            if !self.allocator.supports_extending_lab() {
                self.space.free(limit, end.wrapping_sub(limit));
                end = limit;
            } else {
                rt::dcheck!(self.allocator.is_main_thread());
                self.space_heap().create_filler_object_at(
                    limit,
                    end.wrapping_sub(limit) as i32,
                    ClearFreedMemoryMode::new(false),
                    optional_2::new(),
                );
            }
        }
        self.set_linear_allocation_area(start, limit, end);
        self.space.add_range_to_active_system_pages(page, start, limit);
        true
    }

    pub unsafe fn try_extend_lab(&self, size_in_bytes: i32) -> bool {
        if !self.allocator.supports_extending_lab() {
            return false;
        }
        let current_top = self.allocator.top();
        if current_top == NULL_ADDRESS {
            return false;
        }
        let current_limit = self.allocator.limit();
        let max_limit = self.allocator.extended_limit();
        if current_top.wrapping_add(size_in_bytes as usize) > max_limit {
            return false;
        }
        self.allocator.advance_allocation_observers();
        let new_limit = self.allocator.compute_limit(current_top, max_limit, size_in_bytes as usize);
        self.allocator.extend_lab(new_limit);
        rt::dcheck!(self.allocator.is_main_thread());
        self.space_heap().create_filler_object_at(
            new_limit,
            max_limit.wrapping_sub(new_limit) as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        let page = NormalPage::from_address(current_top);
        // No need to create a black allocation area since new space doesn't use
        // black allocation.
        rt::dcheck!(matches!(self.allocator.identity(), AllocationSpace::NEW_SPACE));
        self.space.add_range_to_active_system_pages(page, current_limit, new_limit);
        true
    }

    pub unsafe fn free_linear_allocation_area(&self) {
        if !self.allocator.is_lab_valid() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(self.space.mutex()));
        self.free_linear_allocation_area_unsynchronized();
    }

    pub unsafe fn free_linear_allocation_area_unsynchronized(&self) {
        if !self.allocator.is_lab_valid() {
            return;
        }
        let current_top = self.allocator.top();
        let current_limit = self.allocator.limit();
        let current_max_limit = self.allocator.extended_limit();
        rt::dcheck!(!!self.allocator.supports_extending_lab() || current_max_limit == current_limit);
        self.allocator.advance_allocation_observers();
        if !FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            if current_top != current_limit && self.allocator.is_black_allocation_enabled() {
                NormalPage::from_address(current_top).destroy_black_area(current_top, current_limit);
            }
        }
        self.allocator.reset_lab(NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
        rt::dcheck!(current_limit >= current_top);
        // DCHECK_IMPLIES(current_limit - current_top >= 2 * TAGGED_SIZE,
        //     space_heap()->marking_state()->is_unmarked(HeapObject::FromAddress(current_top)));
        self.space.free(current_top, current_max_limit.wrapping_sub(current_top));
    }
}

impl LinearAreaOriginalData {
    pub unsafe fn get_top_and_limit(&self) -> pair<usize, usize> {
        let _guard = rt::scoped(MutexGuard::from_mutex(self.mutex.p()));
        make_pair_3(self.original_top, self.original_limit)
    }

    pub unsafe fn set_top_and_limit(&self, top: usize, limit: usize) {
        let _guard = rt::scoped(MutexGuard::from_mutex(self.mutex.p()));
        self.m().original_top = top;
        self.m().original_limit = limit;
    }
}
