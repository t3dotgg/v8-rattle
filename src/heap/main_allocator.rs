// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/main-allocator-inl.h, src/heap/main-allocator.cc, src/heap/main-allocator.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_maybe::Dtor;
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{Construct_2, Delete, default_delete, unique_ptr};
use crate::lib::optional::{
    OptionalAllocationCounter, OptionalLinearAreaOriginalData, OptionalMoveBaseUsizePair, OptionalMoveBaseVMStateGC,
    OptionalMutexGuard, __optional_destruct_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::utility::{make_pair_2, pair};
use crate::opaque::IsNewGenerationTag;
use crate::src::base::build_config::REGULAR_PAGE_SIZE;
use crate::src::base::logging::{check, check_le, check_not_null, cmp_lt_impl_lhs, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize, StrongAlias, eq};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, CODE_ALIGNMENT, DOUBLE_ALIGNMENT_MASK,
    DOUBLE_SIZE, GarbageCollector, TAGGED_SIZE, ThreadKind,
};
use crate::src::copies::base::macros::round_down_with_isize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::free_list::FreeList;
use crate::src::heap::gc_tracer::GCTracerScope;
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, PagedSpaceForNewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{ConcurrentAllocationMutex, PagedSpaceBase};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::spaces::{PageIterator, SpaceWithLinearArea};
use crate::src::heap::sweeper::{Sweeper, SweepingMode};
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_usize_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorPolicy {
    pub vptr: *const rt::Table,
    pub allocator: *mut MainAllocator,
}

impl AllocatorPolicy {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AllocatorPolicyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Sets up a linear allocation area that fits the given number of bytes.
    /// Returns false if there is not enough space and the caller has to retry
    /// after collecting garbage.
    /// Writes to `max_aligned_size` the actual number of bytes used for checking
    /// that there is enough space.
    #[inline(always)]
    pub unsafe fn ensure_allocation(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        ((**(this as *const *const AllocatorPolicyVtable)).ensure_allocation)(
            this,
            size_in_bytes,
            alignment as u8,
            origin as i32,
        )
    }

    #[inline(always)]
    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        ((**(this as *const *const AllocatorPolicyVtable)).free_linear_allocation_area)(this)
    }

    #[inline(always)]
    pub unsafe fn dyn_supports_extending_lab(this: *const Self) -> bool {
        ((**(this as *const *const AllocatorPolicyVtable)).supports_extending_lab)(this)
    }

    #[inline]
    pub unsafe fn supports_extending_lab(this: *const Self) -> bool { false }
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
        destroy: AllocatorPolicy::destroy,
        delete: |p0| unsafe {
            AllocatorPolicy::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ensure_allocation: |p0, p1, p2, p3| rt::pure_virtual(),
        free_linear_allocation_area: |p0| rt::pure_virtual(),
        supports_extending_lab: AllocatorPolicy::supports_extending_lab,
    },
},));

rt::forward!(AllocatorPolicy as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: *mut SemiSpaceNewSpace,
}

impl SemiSpaceNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocatorPolicy::destroy(this as *mut AllocatorPolicy); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, space: *mut SemiSpaceNewSpace, allocator: *mut MainAllocator) {
        AllocatorPolicy::construct(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = rt::table!(SEMI_SPACE_NEW_SPACE_ALLOCATOR_POLICY_VTABLE);
        (*this).space = space;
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
        destroy: SemiSpaceNewSpaceAllocatorPolicy::destroy,
        delete: |p0| unsafe {
            SemiSpaceNewSpaceAllocatorPolicy::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ensure_allocation: |p0, p1, p2, p3| unsafe {
            SemiSpaceNewSpaceAllocatorPolicy::ensure_allocation(
                p0,
                p1,
                AllocationAlignment::from_raw(p2),
                AllocationOrigin::from_raw(p3),
            )
        },
        free_linear_allocation_area: SemiSpaceNewSpaceAllocatorPolicy::free_linear_allocation_area,
        supports_extending_lab: |p0| unsafe { AllocatorPolicy::supports_extending_lab(p0 as *const AllocatorPolicy) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: *mut PagedSpaceBase,
}

impl PagedSpaceAllocatorPolicy {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PagedSpaceAllocatorPolicyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocatorPolicy::destroy(this as *mut AllocatorPolicy); }
}

rt::forward!(PagedSpaceAllocatorPolicy as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PagedSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn construct(this: *mut Self, space: *mut PagedSpaceBase, allocator: *mut MainAllocator) {
        AllocatorPolicy::construct(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = rt::table!(PAGED_SPACE_ALLOCATOR_POLICY_VTABLE);
        (*this).space = space;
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
            destroy: PagedSpaceAllocatorPolicy::destroy,
            delete: |p0| unsafe {
                PagedSpaceAllocatorPolicy::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ensure_allocation: |p0, p1, p2, p3| unsafe {
                PagedSpaceAllocatorPolicy::ensure_allocation(
                    p0,
                    p1,
                    AllocationAlignment::from_raw(p2),
                    AllocationOrigin::from_raw(p3),
                )
            },
            free_linear_allocation_area: PagedSpaceAllocatorPolicy::free_linear_allocation_area,
            supports_extending_lab: |p0| unsafe {
                AllocatorPolicy::supports_extending_lab(p0 as *const AllocatorPolicy)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpaceAllocatorPolicy {
    pub base: AllocatorPolicy,
    pub space: *mut PagedNewSpace,
    pub paged_space_allocator_policy: unique_ptr<PagedSpaceAllocatorPolicy, default_delete<PagedSpaceAllocatorPolicy>>,
}

impl PagedNewSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).paged_space_allocator_policy);
        AllocatorPolicy::destroy(this as *mut AllocatorPolicy);
    }

    #[inline]
    pub unsafe fn supports_extending_lab(this: *const Self) -> bool { true }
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
            destroy: PagedNewSpaceAllocatorPolicy::destroy,
            delete: |p0| unsafe {
                PagedNewSpaceAllocatorPolicy::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ensure_allocation: |p0, p1, p2, p3| unsafe {
                PagedNewSpaceAllocatorPolicy::ensure_allocation(
                    p0,
                    p1,
                    AllocationAlignment::from_raw(p2),
                    AllocationOrigin::from_raw(p3),
                )
            },
            free_linear_allocation_area: PagedNewSpaceAllocatorPolicy::free_linear_allocation_area,
            supports_extending_lab: PagedNewSpaceAllocatorPolicy::supports_extending_lab,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).original_top = 0;
        (*this).original_limit = 0;
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).mutex); }
}

rt::forward!(LinearAreaOriginalData as Construct_2<0>: construct(this: *mut Self) = Self::construct);
rt::forward!(LinearAreaOriginalData as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainAllocator {
    /// The current main or background thread's LocalHeap. nullptr for GC threads.
    pub local_heap: *mut LocalHeap,
    pub isolate_heap: *mut Heap,
    pub space: *mut SpaceWithLinearArea,
    pub allocation_counter: OptionalAllocationCounter,
    pub allocation_info: *mut LinearAllocationArea,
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
    pub young_pending_allocations: *mut YoungPendingAllocations,
}

impl MainAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).allocator_policy);
        OptionalLinearAreaOriginalData::destroy(&raw mut (*this).linear_area_original_data);
        OptionalAllocationCounter::destroy(&raw mut (*this).allocation_counter);
    }
}

rt::forward!(MainAllocator as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
    pub unsafe fn top(this: *const Self) -> usize { LinearAllocationArea::top((*this).allocation_info) }

    #[inline]
    pub unsafe fn limit(this: *const Self) -> usize { LinearAllocationArea::limit((*this).allocation_info) }

    #[inline]
    pub unsafe fn allocation_info(this: *mut Self) -> *mut LinearAllocationArea { (*this).allocation_info }

    #[inline]
    pub unsafe fn allocation_counter_mut(this: *mut Self) -> *mut AllocationCounter {
        OptionalAllocationCounter::value_mut_2(&raw mut (*this).allocation_counter)
    }

    #[inline]
    pub unsafe fn allocation_counter(this: *const Self) -> *const AllocationCounter {
        OptionalAllocationCounter::value_allocation_counter(&raw const (*this).allocation_counter)
    }

    /// Checks whether the LAB is currently in use.
    #[inline(always)]
    pub unsafe fn is_lab_valid(this: *const Self) -> bool {
        LinearAllocationArea::top((*this).allocation_info) != NULL_ADDRESS
    }

    #[inline]
    pub unsafe fn linear_area_original_data(this: *mut Self) -> *mut LinearAreaOriginalData {
        OptionalLinearAreaOriginalData::value_mut(&raw mut (*this).linear_area_original_data)
    }

    #[inline]
    pub unsafe fn supports_allocation_observer(this: *const Self) -> bool {
        __optional_storage_base::<AllocationCounter, __optional_destruct_base<AllocationCounter>>::has_value(
            &raw const (*this).allocation_counter.base.base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn supports_pending_allocation(this: *const Self) -> bool {
        __optional_storage_base::<LinearAreaOriginalData, __optional_destruct_base<LinearAreaOriginalData>>::has_value(
            &raw const (*this).linear_area_original_data.base.base.base.base.base,
        )
    }

    /// Returns true when this LAB is used during GC.
    #[inline]
    pub unsafe fn in_gc(this: *const Self) -> bool { (*this).local_heap.is_null() }

    #[inline]
    pub unsafe fn extended_limit(this: *const Self) -> usize { (*this).extended_limit }

    #[inline]
    pub unsafe fn supports_extending_lab(this: *const Self) -> bool { (*this).supports_extending_lab }

    #[inline]
    pub unsafe fn local_heap(this: *const Self) -> *mut LocalHeap { (*this).local_heap }

    /// The heap for the current thread (respectively LocalHeap). See comment for
    /// `space_heap()` as well.
    #[inline]
    pub unsafe fn isolate_heap(this: *const Self) -> *mut Heap { (*this).isolate_heap }
}

impl rt::Destroy for MainAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MainAllocator) { MainAllocator::destroy(this) }
}

impl MainAllocator {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn allocate_raw(
        this: *mut Self,
        mut size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
        hint: AllocationHint,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        rt::dcheck!(Self::in_gc(this) == matches!(origin, AllocationOrigin::GC));
        rt::dcheck!(Self::in_gc(this) == Heap::is_in_gc(Self::isolate_heap(this)));
        let result: AllocationResult = if !matches!(alignment, AllocationAlignment::TaggedAligned) {
            Self::allocate_fast_aligned(this, size_in_bytes, ptr::null_mut(), alignment, origin)
        } else {
            Self::allocate_fast_unaligned(this, size_in_bytes, origin)
        };
        if result.is_failure() {
            return Self::allocate_raw_slow(this, size_in_bytes, alignment, origin);
        }
        result
    }

    /// Allocates an object from the linear allocation area. Assumes that the
    /// linear allocation area is large enough to fit the object.
    #[inline(always)]
    pub unsafe fn allocate_fast_unaligned(
        this: *mut Self,
        mut size_in_bytes: SafeHeapObjectSize,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        if !LinearAllocationArea::can_increment_top(
            Self::allocation_info(this),
            *SafeHeapObjectSize::value_mut(&raw mut size_in_bytes) as usize,
        ) {
            return AllocationResult::failure();
        }
        let obj = HeapObject::from_address(LinearAllocationArea::increment_top(
            Self::allocation_info(this),
            *SafeHeapObjectSize::value_mut(&raw mut size_in_bytes) as usize,
        ));
        rt::dcheck!(
            !matches!((*this).black_allocation, BlackAllocation::AlwaysEnabled)
                || (*Heap::marking_state(Self::space_heap(this))).base.is_marked(obj)
        );
        AllocationResult::from_object(obj)
    }

    /// Tries to allocate an aligned object from the linear allocation area.
    /// Returns nullptr if the linear allocation area does not fit the object.
    /// Otherwise, returns the object pointer and writes the allocation size
    /// (object size + alignment filler size) to the result_aligned_size_in_bytes.
    #[inline(always)]
    pub unsafe fn allocate_fast_aligned(
        this: *mut Self,
        mut size_in_bytes: SafeHeapObjectSize,
        result_aligned_size_in_bytes: *mut SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let top = LinearAllocationArea::top(Self::allocation_info(this));
        let filler_size = Self::get_fill_to_align(top, alignment);
        let mut aligned_size_in_bytes = SafeHeapObjectSize::new(
            (*SafeHeapObjectSize::value_mut(&raw mut size_in_bytes)).wrapping_add(filler_size as u32),
        );
        if !LinearAllocationArea::can_increment_top(
            Self::allocation_info(this),
            *SafeHeapObjectSize::value_mut(&raw mut aligned_size_in_bytes) as usize,
        ) {
            return AllocationResult::failure();
        }
        let mut obj = HeapObject::from_address(LinearAllocationArea::increment_top(
            Self::allocation_info(this),
            *SafeHeapObjectSize::value_mut(&raw mut aligned_size_in_bytes) as usize,
        ));
        if !result_aligned_size_in_bytes.is_null() {
            *result_aligned_size_in_bytes = aligned_size_in_bytes;
        }
        if filler_size > 0 {
            obj = Heap::precede_with_filler(Self::space_heap(this), obj, filler_size);
        }
        rt::dcheck!(
            !matches!((*this).black_allocation, BlackAllocation::AlwaysEnabled)
                || (*Heap::marking_state(Self::space_heap(this))).base.is_marked(obj)
        );
        AllocationResult::from_object(obj)
    }

    #[inline(always)]
    pub unsafe fn try_free_last(this: *mut Self, object_address: usize, object_size: i32) -> bool {
        if Self::top(this) != NULL_ADDRESS {
            return LinearAllocationArea::decrement_top_if_adjacent(
                Self::allocation_info(this),
                object_address,
                object_size as usize,
            );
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
        this: *mut Self,
        local_heap: *mut LocalHeap,
        space: *mut SpaceWithLinearArea,
        is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
        allocation_info: *mut LinearAllocationArea,
    ) {
        (*this).local_heap = local_heap;
        (*this).isolate_heap = LocalHeap::heap(local_heap);
        (*this).space = space;
        (*this).allocation_counter = OptionalAllocationCounter::new();
        (*this).allocation_info =
            if !allocation_info.is_null() { allocation_info } else { &raw mut (*this).owned_allocation_info };
        (*this).owned_allocation_info = LinearAllocationArea::new();
        (*this).extended_limit = NULL_ADDRESS;
        (*this).linear_area_original_data = OptionalLinearAreaOriginalData::new();
        (*this).allocator_policy = unique_ptr::with_ptr(SpaceWithLinearArea::create_allocator_policy(space, this));
        (*this).supports_extending_lab = AllocatorPolicy::dyn_supports_extending_lab((*this).allocator_policy.arrow());
        (*this).black_allocation = Self::compute_black_allocation(is_new_generation);
        (*this).young_pending_allocations =
            if matches!(BaseSpace::identity(&raw const (*space).base.base), AllocationSpace::NEW_SPACE) {
                Heap::young_pending_allocations((*this).isolate_heap)
            } else {
                ptr::null_mut()
            };
        check_not_null!((*this).local_heap, c"(local_heap_) != nullptr");
        if LocalHeap::is_main_thread((*this).local_heap) {
            OptionalAllocationCounter::emplace_0_3(&raw mut (*this).allocation_counter);
            if !matches!(BaseSpace::identity(&raw const (*(*this).space).base.base), AllocationSpace::NEW_SPACE) {
                OptionalLinearAreaOriginalData::emplace_0_2(&raw mut (*this).linear_area_original_data);
            }
        }
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, space: *mut SpaceWithLinearArea, p3: InGCTag) {
        (*this).local_heap = ptr::null_mut();
        (*this).isolate_heap = heap;
        (*this).space = space;
        (*this).allocation_counter = OptionalAllocationCounter::new();
        (*this).allocation_info = &raw mut (*this).owned_allocation_info;
        (*this).owned_allocation_info = LinearAllocationArea::new();
        (*this).extended_limit = NULL_ADDRESS;
        (*this).linear_area_original_data = OptionalLinearAreaOriginalData::new();
        (*this).allocator_policy = unique_ptr::with_ptr(SpaceWithLinearArea::create_allocator_policy(space, this));
        (*this).supports_extending_lab = false;
        (*this).black_allocation = BlackAllocation::AlwaysDisabled;
        (*this).young_pending_allocations = ptr::null_mut();
        // DCHECK(!allocation_counter.has_value());
        // DCHECK(!linear_area_original_data.has_value());
    }

    pub unsafe fn align_top_for_testing(this: *mut Self, alignment: AllocationAlignment, offset: i32) -> usize {
        rt::dcheck!(Self::top(this) != 0);
        let filler_size = Self::get_fill_to_align(Self::top(this), alignment);
        if filler_size.wrapping_add(offset) != 0 {
            Heap::create_filler_object_at(
                Self::space_heap(this),
                Self::top(this),
                filler_size.wrapping_add(offset),
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            LinearAllocationArea::increment_top(Self::allocation_info(this), filler_size.wrapping_add(offset) as usize);
        }
        Self::top(this)
    }

    pub unsafe fn allocate_raw_force_alignment_for_testing(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        let safe_size_in_bytes = SafeHeapObjectSize::new(size_in_bytes as u32);
        let result = Self::allocate_fast_aligned(this, safe_size_in_bytes, ptr::null_mut(), alignment, origin);
        if result.is_failure() { Self::allocate_raw_slow(this, safe_size_in_bytes, alignment, origin) } else { result }
    }

    pub unsafe fn is_black_allocation_enabled(this: *const Self) -> bool {
        if matches!((*this).black_allocation, BlackAllocation::AlwaysDisabled) {
            return false;
        }
        if matches!((*this).black_allocation, BlackAllocation::AlwaysEnabled) {
            return true;
        }
        rt::dcheck!(matches!((*this).black_allocation, BlackAllocation::EnabledOnMarking));
        IncrementalMarking::black_allocation(Heap::incremental_marking(Self::space_heap(this)))
    }

    pub unsafe fn add_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        // Adding an allocation observer may decrease the inline allocation limit, so
        // we check here that we don't have an existing LAB.
        check!(
            !AllocationCounter::is_step_in_progress(Self::allocation_counter_mut(this)),
            c"!allocation_counter().IsStepInProgress()"
        );
        rt::dcheck!(!Self::is_lab_valid(this));
        AllocationCounter::add_allocation_observer(Self::allocation_counter_mut(this), observer);
    }

    pub unsafe fn remove_allocation_observer(this: *mut Self, observer: *mut AllocationObserver) {
        // AllocationObserver can remove themselves. So we can't CHECK here that no
        // allocation step is in progress. It is also okay if there are existing LABs
        // because removing an allocation observer can only increase the distance to
        // the next step.
        AllocationCounter::remove_allocation_observer(Self::allocation_counter_mut(this), observer);
    }

    // DCHECK(!is_lab_valid());
    pub unsafe fn pause_allocation_observers(this: *mut Self) {}

    // DCHECK(!is_lab_valid());
    pub unsafe fn resume_allocation_observers(this: *mut Self) {}

    pub unsafe fn advance_allocation_observers(this: *mut Self) {
        if Self::supports_allocation_observer(this)
            && LinearAllocationArea::top(Self::allocation_info(this)) != 0
            && LinearAllocationArea::start(Self::allocation_info(this))
                != LinearAllocationArea::top(Self::allocation_info(this))
        {
            if Heap::is_allocation_observer_active(Self::isolate_heap(this)) {
                AllocationCounter::advance_allocation_observers(
                    Self::allocation_counter_mut(this),
                    LinearAllocationArea::top(Self::allocation_info(this))
                        .wrapping_sub(LinearAllocationArea::start(Self::allocation_info(this))),
                );
            }
            Self::mark_lab_start_initialized(this);
        }
    }

    pub unsafe fn mark_lab_start_initialized(this: *mut Self) {
        LinearAllocationArea::reset_start(Self::allocation_info(this));
    }

    /// Perform an allocation step when the step is reached. size_in_bytes is the
    /// actual size needed for the object (required for invoke_allocation_observers).
    /// aligned_size_in_bytes is the size of the object including the filler right
    /// before it to reach the right alignment (required to DCHECK the start of the
    /// object). allocation_size is the size of the actual allocation which needs to
    /// be used for the accounting. It can be different from aligned_size_in_bytes in
    /// PagedSpace::allocate_raw_aligned, where we have to overallocate in order to be
    /// able to align the allocation afterwards.
    pub unsafe fn invoke_allocation_observers(
        this: *mut Self,
        soon_object: usize,
        size_in_bytes: usize,
        aligned_size_in_bytes: usize,
        allocation_size: usize,
    ) {
        rt::dcheck!(size_in_bytes <= aligned_size_in_bytes);
        rt::dcheck!(aligned_size_in_bytes <= allocation_size);
        rt::dcheck!(size_in_bytes == aligned_size_in_bytes || aligned_size_in_bytes == allocation_size);
        if !Self::supports_allocation_observer(this) || !Heap::is_allocation_observer_active(Self::isolate_heap(this)) {
            return;
        }
        if allocation_size >= AllocationCounter::next_bytes(Self::allocation_counter_mut(this)) {
            // Only the first object in a LAB should reach the next step.
            rt::dcheck!(
                soon_object
                    == LinearAllocationArea::start(Self::allocation_info(this))
                        .wrapping_add(aligned_size_in_bytes)
                        .wrapping_sub(size_in_bytes)
            );
            // Right now the LAB only contains that one object.
            rt::dcheck!(
                LinearAllocationArea::top(Self::allocation_info(this))
                    .wrapping_add(allocation_size)
                    .wrapping_sub(aligned_size_in_bytes)
                    == LinearAllocationArea::limit(Self::allocation_info(this))
            );
            // Ensure that there is a valid object
            Heap::create_filler_object_at(
                Self::space_heap(this),
                soon_object,
                size_in_bytes as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            // Run AllocationObserver::step through the AllocationCounter.
            AllocationCounter::invoke_allocation_observers(
                Self::allocation_counter_mut(this),
                soon_object,
                size_in_bytes,
                allocation_size,
            );
            // Ensure that start/top/limit didn't change.
            // DCHECK_EQ(saved_allocation_info.start(), allocation_info().start());
            // DCHECK_EQ(saved_allocation_info.top(), allocation_info().top());
            // DCHECK_EQ(saved_allocation_info.limit(), allocation_info().limit());
        }
        rt::dcheck!(
            LinearAllocationArea::limit(Self::allocation_info(this))
                .wrapping_sub(LinearAllocationArea::start(Self::allocation_info(this)))
                < AllocationCounter::next_bytes(Self::allocation_counter_mut(this))
        );
    }

    /// Slow path of allocation function
    #[inline(never)]
    pub unsafe fn allocate_raw_slow(
        this: *mut Self,
        mut size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        if !Self::ensure_allocation(this, size_in_bytes, alignment, origin) {
            return AllocationResult::failure();
        }
        let mut max_aligned_size = SafeHeapObjectSize::new(
            (*SafeHeapObjectSize::value_mut(&raw mut size_in_bytes))
                .wrapping_add(Self::get_maximum_fill_to_align(alignment) as u32),
        );
        let mut aligned_size_in_bytes = rt::room!(SafeHeapObjectSize);
        let result =
            Self::allocate_fast_aligned(this, size_in_bytes, &raw mut aligned_size_in_bytes, alignment, origin);
        // DCHECK_GE(max_aligned_size, aligned_size_in_bytes);
        rt::dcheck!(!result.is_failure());
        Self::invoke_allocation_observers(
            this,
            result.to_address(),
            *SafeHeapObjectSize::value_mut(&raw mut size_in_bytes) as usize,
            *SafeHeapObjectSize::value_mut(&raw mut aligned_size_in_bytes) as usize,
            *SafeHeapObjectSize::value_mut(&raw mut max_aligned_size) as usize,
        );
        result
    }

    pub unsafe fn make_linear_allocation_area_iterable(this: *mut Self) {
        if !Self::is_lab_valid(this) {
            return;
        }
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != current_limit {
            Heap::create_filler_object_at(
                Self::space_heap(this),
                current_top,
                current_limit.wrapping_sub(current_top) as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
        }
    }

    pub unsafe fn mark_linear_allocation_area_black(this: *mut Self) {
        rt::dcheck!(Self::is_black_allocation_enabled(this));
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != NULL_ADDRESS && current_top != current_limit {
            NormalPage::create_black_area(
                NormalPage::from_allocation_area_address(current_top),
                current_top,
                current_limit,
            );
        }
    }

    pub unsafe fn unmark_linear_allocation_area(this: *mut Self) {
        let current_top = Self::top(this);
        let current_limit = Self::limit(this);
        if current_top != NULL_ADDRESS && current_top != current_limit {
            NormalPage::destroy_black_area(
                NormalPage::from_allocation_area_address(current_top),
                current_top,
                current_limit,
            );
        }
    }

    pub unsafe fn free_linear_allocation_area_and_reset_free_list(this: *mut Self) {
        Self::free_linear_allocation_area(this);
        let main_space = Heap::paged_space(Self::space_heap(this), Self::identity(this) as i32) as *mut PagedSpaceBase;
        PagedSpaceBase::reset_free_list(main_space);
    }

    pub unsafe fn move_original_top_forward(this: *mut Self) {
        if Self::supports_pending_allocation(this) {
            LinearAreaOriginalData::set_top_and_limit(
                Self::linear_area_original_data(this),
                Self::top(this),
                Self::extended_limit(this),
            );
        }
        if !(*this).young_pending_allocations.is_null() {
            YoungPendingAllocations::update_lab(
                (*this).young_pending_allocations,
                Self::top(this),
                Self::extended_limit(this),
            );
        }
    }

    pub unsafe fn reset_lab(this: *mut Self, start: usize, end: usize, extended_end: usize) {
        rt::dcheck!(start <= end);
        rt::dcheck!(end <= extended_end);
        rt::dcheck!(!!Self::supports_extending_lab(this) || end == extended_end);
        if Self::is_lab_valid(this) {
            BasePage::update_high_water_mark(Self::top(this));
        }
        // This is going to overestimate a bit of the total allocated bytes, since the
        // LAB was not used yet. However the leftover compared to the LAB itself is
        // quite small, so it seems tolerable.
        if !(*this).local_heap.is_null() {
            Heap::add_total_allocated_bytes(LocalHeap::heap((*this).local_heap), end.wrapping_sub(start));
        }
        LinearAllocationArea::reset(Self::allocation_info(this), start, end);
        (*this).extended_limit = extended_end;
        if Self::supports_pending_allocation(this) {
            LinearAreaOriginalData::set_top_and_limit(Self::linear_area_original_data(this), start, extended_end);
        }
        if !(*this).young_pending_allocations.is_null() {
            rt::dcheck!(!Self::supports_pending_allocation(this));
            YoungPendingAllocations::update_lab((*this).young_pending_allocations, start, extended_end);
        }
    }

    pub unsafe fn is_pending_allocation(this: *mut Self, object_address: usize) -> bool {
        rt::dcheck!(Self::supports_pending_allocation(this));
        let pair { first: top, second: limit } =
            LinearAreaOriginalData::get_top_and_limit(Self::linear_area_original_data(this));
        top != 0 && top <= object_address && object_address < limit
    }

    pub unsafe fn ensure_allocation(
        this: *mut Self,
        mut size_in_bytes: SafeHeapObjectSize,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        let _cmp = cmp_lt_impl_lhs(*SafeHeapObjectSize::value_mut(&raw mut size_in_bytes), REGULAR_PAGE_SIZE);
        rt::check!(_cmp, v8_fatal, c"size_in_bytes.value() < kRegularPageSize");
        rt::scoped!(
            optional_2<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>,
            vmstate = optional_2::<VMState<{ StateTag::GC as u16 }>, OptionalMoveBaseVMStateGC>::new()
        );
        if Self::is_main_thread(this) {
            optional_2::emplace_with_arg(&raw mut vmstate, &mut Heap::isolate(Self::isolate_heap(this)));
        }
        AllocatorPolicy::ensure_allocation(
            (*this).allocator_policy.arrow(),
            *SafeHeapObjectSize::value_mut(&raw mut size_in_bytes) as i32,
            alignment,
            origin,
        )
    }

    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        if !Self::is_lab_valid(this) {
            return;
        }
        BasePage::update_high_water_mark(Self::top(this));
        AllocatorPolicy::free_linear_allocation_area((*this).allocator_policy.arrow());
        if !(*this).young_pending_allocations.is_null() {
            YoungPendingAllocations::remove_lab((*this).young_pending_allocations);
        }
    }

    pub unsafe fn extend_lab(this: *mut Self, limit: usize) {
        rt::dcheck!(Self::supports_extending_lab(this));
        rt::dcheck!(limit <= Self::extended_limit(this));
        LinearAllocationArea::set_limit(Self::allocation_info(this), limit);
    }

    /// When allocation observers are active we may use a lower limit to allow the
    /// observers to 'interrupt' earlier than the natural limit. Given a linear
    /// area bounded by [start, end), this function computes the limit to use to
    /// allow proper observation based on existing observers. min_size specifies
    /// the minimum size that the limited area should have.
    pub unsafe fn compute_limit(this: *const Self, start: usize, end: usize, min_size: usize) -> usize {
        rt::dcheck!(end.wrapping_sub(start) >= min_size);
        // Use the full LAB when allocation observers aren't enabled.
        if !Self::supports_allocation_observer(this) {
            return end;
        }
        // LABs with allocation observers are only used outside GC and on the main
        // thread.
        rt::dcheck!(!Heap::is_in_gc(Self::isolate_heap(this)));
        rt::dcheck!(Self::is_main_thread(this));
        if !Heap::is_inline_allocation_enabled(Self::isolate_heap(this)) {
            // LABs are disabled, so we fit the requested area exactly.
            return start.wrapping_add(min_size);
        }
        // When LABs are enabled, pick the largest possible LAB size by default.
        let mut step_size = end.wrapping_sub(start);
        if Heap::is_allocation_observer_active(Self::isolate_heap(this)) {
            // Ensure there are no unaccounted allocations.
            // DCHECK_EQ(allocation_info().start(), allocation_info().top());
            let step = AllocationCounter::next_bytes(Self::allocation_counter(this));
            rt::dcheck!(step != 0);
            // Generated code may allocate inline from the linear allocation area. To
            // make sure we can observe these allocations, we use a lower limit.
            let rounded_step =
                round_down_with_isize_i32(step.wrapping_sub(1) as i32, Self::object_alignment(this) as isize) as usize;
            step_size = step_size.min(rounded_step);
        }
        if V8_FLAGS.stress_marking.to_value() != 0 {
            step_size = step_size.min(64);
        }
        rt::dcheck!(start.wrapping_add(step_size) <= end);
        start.wrapping_add(step_size.max(min_size))
    }

    pub unsafe fn ensure_allocation_for_testing(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        Self::ensure_allocation(this, SafeHeapObjectSize::new(size_in_bytes as u32), alignment, origin)
    }

    pub unsafe fn object_alignment(this: *const Self) -> i32 {
        if matches!(Self::identity(this), AllocationSpace::CODE_SPACE) { CODE_ALIGNMENT as i32 } else { TAGGED_SIZE }
    }

    pub unsafe fn get_maximum_fill_to_align(alignment: AllocationAlignment) -> i32 {
        match alignment {
            AllocationAlignment::TaggedAligned => 0,
            AllocationAlignment::DoubleAligned | AllocationAlignment::DoubleUnaligned => DOUBLE_SIZE - TAGGED_SIZE,
        }
    }

    pub unsafe fn identity(this: *const Self) -> AllocationSpace {
        BaseSpace::identity(&raw const (*(*this).space).base.base)
    }

    pub unsafe fn is_main_thread(this: *const Self) -> bool {
        !Self::in_gc(this) && LocalHeap::is_main_thread(Self::local_heap(this))
    }

    /// Returns true when this LAB is used during GC and the space is in the heap
    /// that is currently collected. This is needed because a GC can directly
    /// promote new space objects into shared space (which might not be currently
    /// collected in worker isolates).
    pub unsafe fn in_gc_for_space(this: *const Self) -> bool {
        Self::in_gc(this) && Self::isolate_heap(this) == Self::space_heap(this)
    }

    pub unsafe fn space_heap(this: *const Self) -> *mut Heap { BaseSpace::heap(&raw const (*(*this).space).base.base) }
}

impl AllocatorPolicy {
    pub unsafe fn construct(this: *mut Self, allocator: *mut MainAllocator) {
        (*this).vptr = rt::table!(ALLOCATOR_POLICY_VTABLE);
        (*this).allocator = allocator;
    }

    pub unsafe fn space_heap(this: *const Self) -> *mut Heap { MainAllocator::space_heap((*this).allocator) }

    pub unsafe fn isolate_heap(this: *const Self) -> *mut Heap { MainAllocator::isolate_heap((*this).allocator) }
}

impl SemiSpaceNewSpaceAllocatorPolicy {
    pub unsafe fn ensure_allocation(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        if MainAllocator::in_gc((*this).base.allocator) {
            OptionalMutexGuard::emplace_with_arg(&raw mut guard, &mut NewSpace::mutex((*this).space as *mut NewSpace));
        }
        Self::free_linear_allocation_area_unsynchronized(this);
        let mut allocation_result = SemiSpaceNewSpace::allocate((*this).space, size_in_bytes, alignment);
        if !optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::to_bool(&raw const allocation_result) {
            if !SemiSpaceNewSpace::reached_target_capacity((*this).space) {
                // If allocation failed even though we have not even grown the space to
                // its target capacity yet, we can bail out early.
                return false;
            }
            if !Heap::should_expand_young_generation_on_slow_allocation(
                BaseSpace::heap((*this).space as *const BaseSpace),
                NormalPage::PAGE_SIZE as usize,
            ) {
                return false;
            }
            optional_2::assign_move(
                &raw mut allocation_result,
                &mut SemiSpaceNewSpace::allocate_on_new_page_beyond_capacity((*this).space, size_in_bytes, alignment),
            );
            if !optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::to_bool(&raw const allocation_result) {
                return false;
            }
        }
        let start =
            (*optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::arrow_mut(&raw mut allocation_result)).first;
        let end = (*optional_2::<pair<usize, usize>, OptionalMoveBaseUsizePair>::arrow_mut(&raw mut allocation_result))
            .second;
        let filler_size = MainAllocator::get_fill_to_align(start, alignment);
        let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
        rt::dcheck!(start.wrapping_add(aligned_size_in_bytes as usize) <= end);
        let limit: usize = if MainAllocator::in_gc((*this).base.allocator) {
            // During GC we allow multiple LABs in new space and since Allocate() above
            // returns the whole remaining page by default, we limit the size of the LAB
            // here.
            let used = aligned_size_in_bytes.max(Self::LAB_SIZE_IN_GC) as usize;
            end.min(start.wrapping_add(used))
        } else {
            MainAllocator::compute_limit((*this).base.allocator, start, end, aligned_size_in_bytes as usize)
        };
        check_le!(limit, end, c"limit <= end");
        if limit != end {
            SemiSpaceNewSpace::free((*this).space, limit, end);
        }
        MainAllocator::reset_lab((*this).base.allocator, start, limit, limit);
        SemiSpace::add_range_to_active_system_pages(
            SemiSpaceNewSpace::to_space_mut((*this).space),
            MainAllocator::top((*this).base.allocator),
            MainAllocator::limit((*this).base.allocator),
        );
        true
    }

    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        if !MainAllocator::is_lab_valid((*this).base.allocator) {
            return;
        }
        rt::scoped!(OptionalMutexGuard, guard = OptionalMutexGuard::new());
        if MainAllocator::in_gc((*this).base.allocator) {
            OptionalMutexGuard::emplace_with_arg(&raw mut guard, &mut NewSpace::mutex((*this).space as *mut NewSpace));
        }
        Self::free_linear_allocation_area_unsynchronized(this);
    }

    pub unsafe fn free_linear_allocation_area_unsynchronized(this: *mut Self) {
        if !MainAllocator::is_lab_valid((*this).base.allocator) {
            return;
        }
        let current_top = MainAllocator::top((*this).base.allocator);
        let current_limit = MainAllocator::limit((*this).base.allocator);
        MainAllocator::advance_allocation_observers((*this).base.allocator);
        MainAllocator::reset_lab((*this).base.allocator, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
        SemiSpaceNewSpace::free((*this).space, current_top, current_limit);
    }
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn construct(this: *mut Self, space: *mut PagedNewSpace, allocator: *mut MainAllocator) {
        AllocatorPolicy::construct(this as *mut AllocatorPolicy, allocator);
        (*this).base.vptr = rt::table!(PAGED_NEW_SPACE_ALLOCATOR_POLICY_VTABLE);
        (*this).space = space;
        let p = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()) as *mut PagedSpaceAllocatorPolicy;
        PagedSpaceAllocatorPolicy::construct(
            p,
            PagedNewSpace::paged_space_mut(space) as *mut PagedSpaceBase,
            allocator,
        );
        (*this).paged_space_allocator_policy = unique_ptr::with_ptr(p);
    }

    pub unsafe fn ensure_allocation(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if !(*PagedNewSpace::paged_space_mut((*this).space)).last_lab_page.is_null() {
            MutablePage::decrease_allocated_lab_size(
                (*PagedNewSpace::paged_space_mut((*this).space)).last_lab_page as *mut MutablePage,
                MainAllocator::limit((*this).base.allocator).wrapping_sub(MainAllocator::top((*this).base.allocator)),
            );
            MainAllocator::extend_lab((*this).base.allocator, MainAllocator::top((*this).base.allocator));
            // No need to write a filler to the remaining lab because it will either be
            // reallocated if the lab can be extended or freed otherwise.
        }
        if !PagedSpaceAllocatorPolicy::ensure_allocation(
            (*this).paged_space_allocator_policy.arrow(),
            size_in_bytes,
            alignment,
            origin,
        ) {
            if !Self::try_allocate_page(this, size_in_bytes, origin) {
                if !Self::wait_for_sweeping_for_allocation(this, size_in_bytes, origin) {
                    return false;
                }
            }
        }
        (*PagedNewSpace::paged_space_mut((*this).space)).last_lab_page =
            NormalPage::from_allocation_area_address(MainAllocator::top((*this).base.allocator));
        rt::dcheck!(!(*PagedNewSpace::paged_space_mut((*this).space)).last_lab_page.is_null());
        MutablePage::increase_allocated_lab_size(
            (*PagedNewSpace::paged_space_mut((*this).space)).last_lab_page as *mut MutablePage,
            MainAllocator::limit((*this).base.allocator).wrapping_sub(MainAllocator::top((*this).base.allocator)),
        );
        if IncrementalMarking::is_minor_marking(Heap::incremental_marking(AllocatorPolicy::space_heap(
            this as *const AllocatorPolicy,
        ))) {
            ConcurrentMarking::reschedule_job_if_needed(
                Heap::concurrent_marking(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                GarbageCollector::MINOR_MARK_SWEEPER,
                TaskPriority::UserVisible,
            );
        }
        true
    }

    pub unsafe fn wait_for_sweeping_for_allocation(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
    ) -> bool {
        // This method should be called only when there are no more pages for main
        // thread to sweep.
        rt::dcheck!(Sweeper::is_sweeping_done_for_space(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            AllocationSpace::NEW_SPACE
        ));
        if !V8_FLAGS.concurrent_sweeping.to_value()
            || !Heap::sweeping_in_progress(AllocatorPolicy::space_heap(this as *const AllocatorPolicy))
        {
            return false;
        }
        let sweeper = Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy));
        if !Sweeper::are_minor_sweeper_tasks_running(sweeper)
            && !Sweeper::should_refill_freelist_for_space(sweeper, AllocationSpace::NEW_SPACE)
        {
            // All pages are already swept and relinked to the free list
            return false;
        }
        // When getting here we know that any unswept new space page is currently
        // being handled by a concurrent sweeping thread. Rather than try to cancel
        // tasks and restart them, we wait "per page". This should be faster.
        let mut begin = PagedNewSpace::begin_mut((*this).space);
        let end = PagedNewSpace::end_mut((*this).space);
        while begin.ne(end) {
            let p = PageIterator::deref(&raw mut begin);
            if !MutablePage::sweeping_done(p as *const MutablePage) {
                Sweeper::wait_for_page_to_be_swept(sweeper, p);
            }
            PageIterator::inc(&raw mut begin);
        }
        PagedSpaceBase::refill_free_list(PagedNewSpace::paged_space_mut((*this).space) as *mut PagedSpaceBase);
        rt::dcheck!(!Sweeper::should_refill_freelist_for_space(sweeper, AllocationSpace::NEW_SPACE));
        PagedSpaceAllocatorPolicy::try_allocation_from_free_list(
            (*this).paged_space_allocator_policy.arrow(),
            size_in_bytes as usize,
            origin,
        )
    }
}

pub unsafe fn is_paged_new_space_at_full_capacity(space: *const PagedNewSpace) -> bool {
    let paged_space = PagedNewSpace::paged_space(space);
    if PagedSpaceForNewSpace::usable_capacity(paged_space) < PagedSpaceForNewSpace::total_capacity(paged_space)
        && PagedSpaceForNewSpace::total_capacity(paged_space)
            .wrapping_sub(PagedSpaceForNewSpace::usable_capacity(paged_space))
            >= NormalPage::PAGE_SIZE as usize
    {
        // Adding another page would exceed the target capacity of the space.
        return false;
    }
    true
}

impl PagedNewSpaceAllocatorPolicy {
    pub unsafe fn try_allocate_page(this: *mut Self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        if is_paged_new_space_at_full_capacity((*this).space)
            && !Heap::should_expand_young_generation_on_slow_allocation(
                BaseSpace::heap((*this).space as *const BaseSpace),
                NormalPage::PAGE_SIZE as usize,
            )
        {
            return false;
        }
        if !PagedSpaceForNewSpace::allocate_page(PagedNewSpace::paged_space_mut((*this).space)) {
            return false;
        }
        PagedSpaceAllocatorPolicy::try_allocation_from_free_list(
            (*this).paged_space_allocator_policy.arrow(),
            size_in_bytes as usize,
            origin,
        )
    }

    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        if !MainAllocator::is_lab_valid((*this).base.allocator) {
            return;
        }
        MutablePage::decrease_allocated_lab_size(
            NormalPage::from_allocation_area_address(MainAllocator::top((*this).base.allocator)) as *mut MutablePage,
            MainAllocator::limit((*this).base.allocator).wrapping_sub(MainAllocator::top((*this).base.allocator)),
        );
        PagedSpaceAllocatorPolicy::free_linear_allocation_area_unsynchronized(
            (*this).paged_space_allocator_policy.arrow(),
        );
    }
}

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn ensure_allocation(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
        origin: AllocationOrigin,
    ) -> bool {
        if matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE) {
            rt::dcheck!(MainAllocator::is_main_thread((*this).base.allocator));
            Heap::start_minor_ms_concurrent_marking_if_needed(AllocatorPolicy::space_heap(
                this as *const AllocatorPolicy,
            ));
        }
        if !matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE)
            && !MainAllocator::in_gc((*this).base.allocator)
        {
            // Start incremental marking before the actual allocation, this allows the
            // allocation function to mark the object black when incremental marking is
            // running.
            Heap::start_incremental_marking_if_allocation_limit_is_reached(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::local_heap((*this).base.allocator),
                Heap::gc_flags_for_incremental_marking(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
            );
        }
        // We don't know exactly how much filler we need to align until space is
        // allocated, so assume the worst case.
        size_in_bytes = size_in_bytes.wrapping_add(MainAllocator::get_maximum_fill_to_align(alignment));
        if LinearAllocationArea::top(MainAllocator::allocation_info((*this).base.allocator))
            .wrapping_add(size_in_bytes as usize)
            <= LinearAllocationArea::limit(MainAllocator::allocation_info((*this).base.allocator))
        {
            return true;
        }
        Self::refill_lab(this, size_in_bytes, origin)
    }

    pub unsafe fn refill_lab(this: *mut Self, size_in_bytes: i32, origin: AllocationOrigin) -> bool {
        // Allocation in this space has failed.
        rt::dcheck!(size_in_bytes >= 0);
        if Self::try_extend_lab(this, size_in_bytes) {
            return true;
        }
        if Self::try_allocation_from_free_list(this, size_in_bytes as usize, origin) {
            return true;
        }
        // Don't steal pages from the shared space of the main isolate if running as a
        // client. The issue is that the concurrent marker may be running on the main
        // isolate and may reach the page and read its flags, which will then end up
        // in a race, when the page of the compaction space will be merged back to the
        // main space. For the same reason, don't take swept pages from the main
        // shared space.
        let running_from_client_isolate_and_allocating_in_shared_space =
            matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::SHARED_SPACE)
                && !Isolate::is_shared_space_isolate(Heap::isolate(AllocatorPolicy::isolate_heap(
                    this as *const AllocatorPolicy,
                )));
        if running_from_client_isolate_and_allocating_in_shared_space {
            // Avoid OOM crash in the GC in order to invoke near_heap_limit_callback after
            // GC and give it a chance to increase the heap limit.
            if !Heap::force_oom(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy))
                && Self::try_expand_and_allocate(this, size_in_bytes as usize, origin)
            {
                return true;
            }
            return false;
        }
        // Sweeping is still in progress. The sweeper doesn't work with black
        // allocated pages, so it's fine for the compaction space to refill the
        // freelist from just swept pages.
        if Heap::sweeping_in_progress(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)) {
            // First try to refill the free-list, concurrent sweeper threads
            // may have freed some objects in the meantime.
            if Sweeper::should_refill_freelist_for_space(
                Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
                MainAllocator::identity((*this).base.allocator),
            ) {
                PagedSpaceBase::dyn_refill_free_list((*this).space);
                // Retry the free list allocation.
                if Self::try_allocation_from_free_list(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
            if Self::contribute_to_sweeping(this, MAX_PAGES_TO_SWEEP as u32) {
                if Self::try_allocation_from_free_list(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        // If there is not enough memory in the compaction space left, try to steal
        // a page from the corresponding "regular" page space.
        // Don't do this though when black allocated pages are enabled and incremental
        // marking is in progress, because otherwise evacuating into a black allocated
        // page will cause the marker to miss the object.
        let incremental_marking_with_black_allocated_pages_is_running = FlagValues::BLACK_ALLOCATED_PAGES.to_value()
            && IncrementalMarking::is_major_marking(Heap::incremental_marking(AllocatorPolicy::space_heap(
                this as *const AllocatorPolicy,
            )));
        if !incremental_marking_with_black_allocated_pages_is_running
            && PagedSpaceBase::is_compaction_space((*this).space)
        {
            rt::dcheck!(!matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE));
            let main_space = Heap::paged_space(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::identity((*this).base.allocator) as i32,
            ) as *mut PagedSpaceBase;
            let page = PagedSpaceBase::remove_page_safe(main_space, size_in_bytes);
            if !page.is_null() {
                // Make sure we don't evacuate into a black allocated page.
                // DCHECK_IMPLIES(v8_flags.black_allocated_pages, !page->is_black_allocated());
                PagedSpaceBase::dyn_add_page((*this).space, page);
                if Self::try_allocation_from_free_list(this, size_in_bytes as usize, origin) {
                    return true;
                }
            }
        }
        if !matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE)
            && Heap::should_expand_old_generation_on_slow_allocation(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                MainAllocator::local_heap((*this).base.allocator),
                origin,
            )
            && Heap::can_expand_old_generation(
                AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                PagedSpaceBase::area_size((*this).space) as usize,
            )
        {
            if Self::try_expand_and_allocate(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        // Try sweeping all pages.
        if Self::contribute_to_sweeping(this, u32::MAX) {
            if Self::try_allocation_from_free_list(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        if !matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE)
            && MainAllocator::in_gc((*this).base.allocator)
            && !Heap::force_oom(AllocatorPolicy::space_heap(this as *const AllocatorPolicy))
        {
            // Avoid OOM crash in the GC in order to invoke near_heap_limit_callback after
            // GC and give it a chance to increase the heap limit.
            if Self::try_expand_and_allocate(this, size_in_bytes as usize, origin) {
                return true;
            }
        }
        false
    }
}

pub const MAX_PAGES_TO_SWEEP: i32 = 1;

impl PagedSpaceAllocatorPolicy {
    pub unsafe fn try_expand_and_allocate(this: *mut Self, size_in_bytes: usize, origin: AllocationOrigin) -> bool {
        // Run in a loop because concurrent threads might allocate from the new free
        // list entries before this thread gets a chance.
        while PagedSpaceBase::try_expand((*this).space, MainAllocator::local_heap((*this).base.allocator), origin) {
            if Self::try_allocation_from_free_list(this, size_in_bytes, origin) {
                return true;
            }
        }
        false
    }

    /// Returns true if allocation may be possible after sweeping.
    pub unsafe fn contribute_to_sweeping(this: *mut Self, max_pages: u32) -> bool {
        if !Heap::sweeping_in_progress_for_space(
            AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
            MainAllocator::identity((*this).base.allocator),
        ) {
            return false;
        }
        if Sweeper::is_sweeping_done_for_space(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator),
        ) {
            return false;
        }
        let is_main_thread = MainAllocator::is_main_thread((*this).base.allocator)
            || (MainAllocator::in_gc((*this).base.allocator)
                && Heap::is_main_thread(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy)));
        let sweeping_scope_kind: ThreadKind = if is_main_thread { ThreadKind::Main } else { ThreadKind::Background };
        let sweeping_scope_id = Sweeper::get_tracing_scope(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator),
            is_main_thread,
        );
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer(AllocatorPolicy::isolate_heap(this as *const AllocatorPolicy)),
            sweeping_scope_id,
            sweeping_scope_kind,
        ));
        // Cleanup invalidated old-to-new refs for compaction space in the
        // final atomic pause.
        let sweeping_mode: SweepingMode = if MainAllocator::in_gc_for_space((*this).base.allocator) {
            SweepingMode::EagerDuringGC
        } else {
            SweepingMode::LazyOrConcurrent
        };
        if !Sweeper::parallel_sweep_space(
            Heap::sweeper(AllocatorPolicy::space_heap(this as *const AllocatorPolicy)),
            MainAllocator::identity((*this).base.allocator),
            sweeping_mode,
            is_main_thread,
            max_pages,
        ) {
            return false;
        }
        PagedSpaceBase::dyn_refill_free_list((*this).space);
        true
    }

    pub unsafe fn set_linear_allocation_area(this: *mut Self, top: usize, limit: usize, end: usize) {
        MainAllocator::reset_lab((*this).base.allocator, top, limit, end);
        if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            return;
        }
        if top != NULL_ADDRESS && top != limit {
            let page = NormalPage::from_allocation_area_address(top);
            if MainAllocator::is_black_allocation_enabled((*this).base.allocator) {
                NormalPage::create_black_area(page, top, limit);
            }
        }
    }

    pub unsafe fn try_allocation_from_free_list(
        this: *mut Self,
        size_in_bytes: usize,
        origin: AllocationOrigin,
    ) -> bool {
        rt::object!(guard = ConcurrentAllocationMutex::construct((*this).space));
        rt::dcheck!(is_aligned_usize_i32(size_in_bytes, TAGGED_SIZE));
        rt::dcheck!(MainAllocator::top((*this).base.allocator) <= MainAllocator::limit((*this).base.allocator));
        // Don't free list allocate if there is linear space available.
        rt::dcheck!(
            MainAllocator::limit((*this).base.allocator).wrapping_sub(MainAllocator::top((*this).base.allocator))
                < size_in_bytes
        );
        let mut new_node_size: usize = 0;
        let new_node = FreeList::allocate(
            (*(*this).space).base.base.free_list.arrow(),
            BaseSpace::heap((*this).space as *const BaseSpace),
            size_in_bytes,
            &raw mut new_node_size,
            origin,
        );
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
        Self::free_linear_allocation_area_unsynchronized(this);
        // Memory in the linear allocation area is counted as allocated.  We may free
        // a little of this again immediately - see below.
        let page = NormalPage::from_heap_object(new_node.base);
        PagedSpaceBase::increase_allocated_bytes((*this).space, new_node_size, page);
        rt::dcheck!(
            LinearAllocationArea::start(MainAllocator::allocation_info((*this).base.allocator))
                == LinearAllocationArea::top(MainAllocator::allocation_info((*this).base.allocator))
        );
        let start = new_node.base.address();
        let mut end = new_node.base.address().wrapping_add(new_node_size);
        let limit = MainAllocator::compute_limit((*this).base.allocator, start, end, size_in_bytes);
        rt::dcheck!(limit <= end);
        rt::dcheck!(size_in_bytes <= limit.wrapping_sub(start));
        if limit != end {
            if !MainAllocator::supports_extending_lab((*this).base.allocator) {
                PagedSpaceBase::free((*this).space, limit, end.wrapping_sub(limit));
                end = limit;
            } else {
                rt::dcheck!(MainAllocator::is_main_thread((*this).base.allocator));
                Heap::create_filler_object_at(
                    AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
                    limit,
                    end.wrapping_sub(limit) as i32,
                    ClearFreedMemoryMode::new(false),
                    optional::<AllocationType>::new_allocation_type(),
                );
            }
        }
        Self::set_linear_allocation_area(this, start, limit, end);
        PagedSpaceBase::add_range_to_active_system_pages((*this).space, page, start, limit);
        true
    }

    pub unsafe fn try_extend_lab(this: *mut Self, size_in_bytes: i32) -> bool {
        if !MainAllocator::supports_extending_lab((*this).base.allocator) {
            return false;
        }
        let current_top = MainAllocator::top((*this).base.allocator);
        if current_top == NULL_ADDRESS {
            return false;
        }
        let current_limit = MainAllocator::limit((*this).base.allocator);
        let max_limit = MainAllocator::extended_limit((*this).base.allocator);
        if current_top.wrapping_add(size_in_bytes as usize) > max_limit {
            return false;
        }
        MainAllocator::advance_allocation_observers((*this).base.allocator);
        let new_limit =
            MainAllocator::compute_limit((*this).base.allocator, current_top, max_limit, size_in_bytes as usize);
        MainAllocator::extend_lab((*this).base.allocator, new_limit);
        rt::dcheck!(MainAllocator::is_main_thread((*this).base.allocator));
        Heap::create_filler_object_at(
            AllocatorPolicy::space_heap(this as *const AllocatorPolicy),
            new_limit,
            max_limit.wrapping_sub(new_limit) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        let page = NormalPage::from_address(current_top);
        // No need to create a black allocation area since new space doesn't use
        // black allocation.
        rt::dcheck!(matches!(MainAllocator::identity((*this).base.allocator), AllocationSpace::NEW_SPACE));
        PagedSpaceBase::add_range_to_active_system_pages((*this).space, page, current_limit, new_limit);
        true
    }

    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        if !MainAllocator::is_lab_valid((*this).base.allocator) {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(PagedSpaceBase::mutex((*this).space)));
        Self::free_linear_allocation_area_unsynchronized(this);
    }

    pub unsafe fn free_linear_allocation_area_unsynchronized(this: *mut Self) {
        if !MainAllocator::is_lab_valid((*this).base.allocator) {
            return;
        }
        let current_top = MainAllocator::top((*this).base.allocator);
        let current_limit = MainAllocator::limit((*this).base.allocator);
        let current_max_limit = MainAllocator::extended_limit((*this).base.allocator);
        rt::dcheck!(
            !!MainAllocator::supports_extending_lab((*this).base.allocator) || current_max_limit == current_limit
        );
        MainAllocator::advance_allocation_observers((*this).base.allocator);
        if !FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            if current_top != current_limit && MainAllocator::is_black_allocation_enabled((*this).base.allocator) {
                NormalPage::destroy_black_area(NormalPage::from_address(current_top), current_top, current_limit);
            }
        }
        MainAllocator::reset_lab((*this).base.allocator, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
        rt::dcheck!(current_limit >= current_top);
        // DCHECK_IMPLIES(current_limit - current_top >= 2 * TAGGED_SIZE,
        //     space_heap()->marking_state()->is_unmarked(HeapObject::FromAddress(current_top)));
        PagedSpaceBase::free((*this).space, current_top, current_max_limit.wrapping_sub(current_top));
    }
}

impl LinearAreaOriginalData {
    pub unsafe fn get_top_and_limit(this: *const Self) -> pair<usize, usize> {
        let _guard = rt::scoped(MutexGuard::from_mutex(&raw mut (*(this as *mut Self)).mutex));
        make_pair_2((*this).original_top, (*this).original_limit)
    }

    pub unsafe fn set_top_and_limit(this: *mut Self, top: usize, limit: usize) {
        let _guard = rt::scoped(MutexGuard::from_mutex(&raw mut (*this).mutex));
        (*this).original_top = top;
        (*this).original_limit = limit;
    }
}
