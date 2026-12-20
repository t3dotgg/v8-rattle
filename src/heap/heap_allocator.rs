// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-allocator-inl.h, src/heap/heap-allocator.cc, src/heap/heap-allocator.h

use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::lib::atomic::{
    AtomicBaseI32, AtomicBaseTrue, AtomicBaseUsize, AtomicI32, AtomicUsize, CxxAtomicImplI32, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl,
};
use crate::lib::optional::{OptionalDestructBaseTrue, OptionalMoveBaseMainAllocator, optional, optional_2};
use crate::lib::vector::VectorHeapObjectAllocationTracker;
use crate::opaque::{
    HeapObjectSizeTag, IsNewGenerationTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag,
};
use crate::src::api::api::Call;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_gt_2, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::assert_scope::{PerThreadAssertScope_2, PerThreadAssertType};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason,
    MAX_REGULAR_HEAP_OBJECT_SIZE, is_shared_allocation_type, requested_gc_kind,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::{Heap, HeapObjectAllocationTrackerVtable};
use crate::src::heap::large_page::{CastTraitsLargePage, LargePage};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace, SharedTrustedLargeObjectSpace,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{MainAllocator, NEW_GENERATION_STATIC, OLD_GENERATION_STATIC};
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::{Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{should_zap_garbage, zap_code_block};
use crate::src::init::v8::{HEAP_OOM, V8};
use crate::src::objects::casting::try_cast_base_page;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;

/// Allocator for the main thread. All exposed functions internally call the
/// right bottleneck.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocator {
    pub pending_large_object: AtomicUsize,
    pub local_heap: *mut LocalHeap,
    pub heap: *mut Heap,
    pub young_pending_allocations: *mut YoungPendingAllocations,
    pub max_regular_code_object_size: i32,
    pub spaces: [*mut Space; (AllocationSpace::LAST_SPACE as i32 + 1) as usize],
    pub read_only_space: *mut ReadOnlySpace,
    pub new_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub old_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub trusted_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub code_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    /// Allocators and large-object spaces for the shared spaces. Remain
    /// std::nullopt / nullptr when `!isolate->has_shared_space()`; nullptr
    /// initialization is required so unexpected shared allocations triggered by
    /// in-sandbox corruption fail safely on a null dereference.
    pub shared_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub shared_trusted_space_allocator: optional_2<MainAllocator, OptionalMoveBaseMainAllocator>,
    pub shared_lo_space: *mut OldLargeObjectSpace,
    pub shared_trusted_lo_space: *mut SharedTrustedLargeObjectSpace,
    pub last_young_allocation: optional<usize>,
    pub last_young_allocation_pointer: *mut usize,
    /// Specifies how many allocations should be performed until returning
    /// allocation failure (which will eventually lead to garbage collection).
    /// Allocation will fail for any values <=0. See `update_allocation_timeout()`
    /// for how the new timeout is computed.
    pub allocation_timeout: optional<i32>,
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(
            &raw mut (*this).shared_trusted_space_allocator,
        );
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).shared_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).code_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).trusted_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).old_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::destroy(&raw mut (*this).new_space_allocator);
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
    pub const fn allocation_retry_mode(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapAllocator {
    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> optional<i32> { (*this).allocation_timeout }

    #[inline]
    pub unsafe fn new_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).new_space_allocator)
    }

    #[inline]
    pub unsafe fn old_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).old_space_allocator)
    }

    #[inline]
    pub unsafe fn trusted_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(
            &raw mut (*this).trusted_space_allocator,
        )
    }

    #[inline]
    pub unsafe fn code_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).code_space_allocator)
    }

    #[inline]
    pub unsafe fn shared_space_allocator(this: *mut Self) -> *mut MainAllocator {
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::value_mut_2(&raw mut (*this).shared_space_allocator)
    }

    // Include the non-inl header before the rest of the headers.

    /// Returns the maximum size a regular (non-large) object can have for the
    /// given allocation type. This takes into account allocating in the code
    /// space, for which the size of the allocatable space per V8 page may depend
    /// on the OS page size at runtime. You may use MAX_REGULAR_HEAP_OBJECT_SIZE as a
    /// constant instead if you know the allocation isn't in the code spaces.
    #[inline(always)]
    pub unsafe fn max_regular_heap_object_size(this: *const Self, allocation: AllocationType) -> i32 {
        if matches!(allocation, AllocationType::Code) {
            return (*this).max_regular_code_object_size;
        }
        MAX_REGULAR_HEAP_OBJECT_SIZE
    }

    #[inline(always)]
    pub unsafe fn code_lo_space(this: *const Self) -> *mut CodeLargeObjectSpace {
        (*this).spaces[9] as *mut CodeLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).spaces[8] as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn shared_lo_space(this: *const Self) -> *mut OldLargeObjectSpace { (*this).shared_lo_space }

    #[inline(always)]
    pub unsafe fn new_lo_space(this: *const Self) -> *mut NewLargeObjectSpace {
        (*this).spaces[7] as *mut NewLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn read_only_space(this: *const Self) -> *mut ReadOnlySpace { (*this).read_only_space }

    #[inline(always)]
    pub unsafe fn trusted_lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).spaces[12] as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn shared_trusted_lo_space(this: *const Self) -> *mut OldLargeObjectSpace {
        (*this).shared_trusted_lo_space as *mut OldLargeObjectSpace
    }

    #[inline(always)]
    pub unsafe fn pending_large_object(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).pending_large_object.base.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline(always)]
    pub unsafe fn can_allocate_in_read_only_space(this: *const Self) -> bool {
        ReadOnlySpace::writable(Self::read_only_space(this))
    }

    /// Supports all `AllocationType` types. Use when type is statically known.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn allocate_raw<const TYPE: u8>(
        this: *mut Self,
        size_in_bytes: i32,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        check!(
            PerThreadAssertScope_2::<true, { PerThreadAssertType::HEAP_ALLOCATION_ASSERT as u32 }>::is_allowed::<4, 0>(
            ),
            c"AllowHeapAllocationInRelease::IsAllowed()"
        );
        // We need to have entered the isolate before allocating.
        if FlagValues::SINGLE_GENERATION.value() && TYPE == AllocationType::Young as u8 {
            return Self::allocate_raw_allocation_type(
                this,
                size_in_bytes,
                AllocationType::Old,
                origin,
                alignment,
                AllocationHint::new(),
            );
        }
        if (*this).allocation_timeout.base.base.base.base.base.has_value() && Self::reached_allocation_timeout(this) {
            return AllocationResult::failure();
        }
        if Heap::can_safepoint((*this).heap) {
            LocalHeap::safepoint((*this).local_heap);
        }
        let large_object_threshold =
            Self::max_regular_heap_object_size(this, AllocationType::allocation_type(TYPE)) as usize;
        let large_object = size_in_bytes as usize > large_object_threshold;
        let mut object = TaggedHeapObject::new();
        let allocation: AllocationResult = if large_object {
            Self::allocate_raw_large_internal(
                this,
                size_in_bytes,
                AllocationType::allocation_type(TYPE),
                origin,
                alignment,
                hint,
            )
        } else {
            // After checking against the large object threshold, we know that this is a
            // regular object size.
            let regular_size_in_bytes = StrongAlias::<HeapObjectSizeTag, u32>::from_move(size_in_bytes as u32);
            match AllocationType::allocation_type(TYPE) {
                AllocationType::Young => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).new_space_allocator,
                    ),
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
                AllocationType::Map | AllocationType::Old => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).old_space_allocator,
                    ),
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
                AllocationType::Code => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).code_space_allocator,
                    ),
                    regular_size_in_bytes,
                    AllocationAlignment::TaggedAligned,
                    origin,
                    hint,
                ),
                AllocationType::ReadOnly => {
                    ReadOnlySpace::allocate_raw(Self::read_only_space(this), size_in_bytes, alignment)
                }
                AllocationType::SharedMap | AllocationType::SharedOld => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).shared_space_allocator,
                    ),
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
                AllocationType::Trusted => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).trusted_space_allocator,
                    ),
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
                AllocationType::SharedTrusted => MainAllocator::allocate_raw(
                    optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                        &raw mut (*this).shared_trusted_space_allocator,
                    ),
                    regular_size_in_bytes,
                    alignment,
                    origin,
                    hint,
                ),
            }
        };
        if allocation.to::<TaggedHeapObject, HeapObject>(&raw mut object) {
            if should_zap_garbage() && AllocationType::Code == AllocationType::allocation_type(TYPE) {
                zap_code_block(object.address(), size_in_bytes);
            }
            if LocalHeap::is_main_thread((*this).local_heap) {
                for tracker in rt::each(
                    VectorHeapObjectAllocationTracker::begin(&raw mut (*(*this).heap).allocation_trackers).__i,
                    VectorHeapObjectAllocationTracker::end(&raw mut (*(*this).heap).allocation_trackers).__i,
                ) {
                    ((**(*tracker as *const *const HeapObjectAllocationTrackerVtable)).allocation_event)(
                        *tracker,
                        object.address(),
                        size_in_bytes,
                    );
                }
            }
        }
        allocation
    }

    /// Supports all `AllocationType` types and allows specifying retry handling.
    #[inline(always)]
    pub unsafe fn allocate_raw_with<const MODE: u32>(
        this: *mut Self,
        mut size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        size = size;
        let object = Self::try_bump_pointer(this, size, allocation, alignment);
        if object != NULL_ADDRESS {
            return HeapObject::from_address(object);
        }
        Self::allocate_raw_or_retry(
            this,
            AllocationRetryMode::allocation_retry_mode(MODE),
            size,
            allocation,
            origin,
            alignment,
            hint,
        )
    }

    /// Supports all `AllocationType` types.
    ///
    /// Returns a failed result on an unsuccessful allocation attempt.
    #[inline(always)]
    pub unsafe fn allocate_raw_allocation_type(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        match type_ {
            AllocationType::Young => {
                Self::allocate_raw::<{ AllocationType::Young as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Old => {
                Self::allocate_raw::<{ AllocationType::Old as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Code => {
                Self::allocate_raw::<{ AllocationType::Code as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Map => {
                Self::allocate_raw::<{ AllocationType::Map as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::ReadOnly => {
                Self::allocate_raw::<{ AllocationType::ReadOnly as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedMap => {
                Self::allocate_raw::<{ AllocationType::SharedMap as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedOld => {
                Self::allocate_raw::<{ AllocationType::SharedOld as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::Trusted => {
                Self::allocate_raw::<{ AllocationType::Trusted as u8 }>(this, size_in_bytes, origin, alignment, hint)
            }
            AllocationType::SharedTrusted => Self::allocate_raw::<{ AllocationType::SharedTrusted as u8 }>(
                this,
                size_in_bytes,
                origin,
                alignment,
                hint,
            ),
        }
    }

    /// Allocates in the linear allocation area of the young or the old space if
    /// nothing else has to be done, or gives null. AllocateRaw() does the same and
    /// everything else.
    #[inline(always)]
    pub unsafe fn try_bump_pointer(
        this: *mut Self,
        size: i32,
        allocation: AllocationType,
        alignment: AllocationAlignment,
    ) -> usize {
        // There is something to do for each allocation.
        NULL_ADDRESS
    }

    pub unsafe fn construct(this: *mut Self, local_heap: *mut LocalHeap) {
        (*this).pending_large_object = AtomicUsize::from_d(NULL_ADDRESS);
        (*this).local_heap = local_heap;
        (*this).heap = LocalHeap::heap(local_heap);
        (*this).young_pending_allocations = std::ptr::null_mut::<YoungPendingAllocations>();
        (*this).max_regular_code_object_size = 0;
        (*this).read_only_space = std::ptr::null_mut::<ReadOnlySpace>();
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).new_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).old_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).trusted_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).code_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(&raw mut (*this).shared_space_allocator);
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::construct(
            &raw mut (*this).shared_trusted_space_allocator,
        );
        (*this).shared_lo_space = std::ptr::null_mut::<OldLargeObjectSpace>();
        (*this).shared_trusted_lo_space = std::ptr::null_mut::<SharedTrustedLargeObjectSpace>();
        (*this).last_young_allocation = optional::<usize>::new_2();
        (*this).last_young_allocation_pointer = std::ptr::null_mut::<usize>();
        (*this).allocation_timeout = optional::<i32>::new_2();
    }

    /// Set up all LABs for this LocalHeap.
    pub unsafe fn setup(this: *mut Self) {
        (*this).max_regular_code_object_size = MemoryChunkLayout::max_regular_code_object_size();
        let mut i = AllocationSpace::FIRST_SPACE as i32;
        while i <= AllocationSpace::LAST_SPACE as i32 {
            *(&raw mut (*this).spaces as *mut *mut Space).offset(i as isize) = Heap::space((*this).heap, i);
            i += 1;
        }
        if (!Heap::new_space((*this).heap).is_null() || FlagValues::STICKY_MARK_BITS.to_bool())
            && LocalHeap::is_main_thread((*this).local_heap)
        {
            let new_allocation_info =
                IsolateData::new_allocation_info(Isolate::isolate_data_mut(Heap::isolate((*this).heap)));
            (*this).young_pending_allocations = Heap::young_pending_allocations((*this).heap);
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_local_heap::<SpaceWithLinearArea>(
                &raw mut (*this).new_space_allocator,
                &raw mut (*this).local_heap,
                &mut if FlagValues::STICKY_MARK_BITS.to_bool() {
                    Heap::sticky_space((*this).heap) as *mut SpaceWithLinearArea
                } else {
                    Heap::new_space((*this).heap) as *mut SpaceWithLinearArea
                },
                NEW_GENERATION_STATIC.p(),
                &raw const new_allocation_info,
            );
        }
        if LocalHeap::is_main_thread((*this).local_heap) {
            (*this).last_young_allocation_pointer =
                IsolateData::last_young_allocation_address(Isolate::isolate_data_mut(Heap::isolate((*this).heap)))
                    as *mut usize;
        } else {
            optional::<usize>::emplace_0(&raw mut (*this).last_young_allocation, NULL_ADDRESS_STATIC.p());
            (*this).last_young_allocation_pointer =
                optional::<usize>::value_mut(&raw mut (*this).last_young_allocation);
        }
        let old_allocation_info: *mut LinearAllocationArea = if LocalHeap::is_main_thread((*this).local_heap) {
            IsolateData::old_allocation_info(Isolate::isolate_data_mut(Heap::isolate((*this).heap)))
        } else {
            std::ptr::null_mut::<LinearAllocationArea>()
        };
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_local_heap::<OldSpace>(
            &raw mut (*this).old_space_allocator,
            &raw mut (*this).local_heap,
            &mut Heap::old_space((*this).heap),
            OLD_GENERATION_STATIC.p(),
            &raw const old_allocation_info,
        );
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<
            LocalHeap,
            TrustedSpace,
            StrongAlias<IsNewGenerationTag, bool>,
        >(
            &raw mut (*this).trusted_space_allocator,
            &raw mut (*this).local_heap,
            &mut Heap::trusted_space((*this).heap),
            OLD_GENERATION_STATIC.p(),
        );
        optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<
            LocalHeap,
            CodeSpace,
            StrongAlias<IsNewGenerationTag, bool>,
        >(
            &raw mut (*this).code_space_allocator,
            &raw mut (*this).local_heap,
            &mut Heap::code_space((*this).heap),
            OLD_GENERATION_STATIC.p(),
        );
        if Isolate::has_shared_space(Heap::isolate((*this).heap)) {
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<
                LocalHeap,
                PagedSpace,
                StrongAlias<IsNewGenerationTag, bool>,
            >(
                &raw mut (*this).shared_space_allocator,
                &raw mut (*this).local_heap,
                &mut Heap::shared_allocation_space((*this).heap),
                OLD_GENERATION_STATIC.p(),
            );
            (*this).shared_lo_space = Heap::shared_lo_allocation_space((*this).heap);
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::emplace_ptr_ref_ptr::<
                LocalHeap,
                SharedTrustedSpace,
                StrongAlias<IsNewGenerationTag, bool>,
            >(
                &raw mut (*this).shared_trusted_space_allocator,
                &raw mut (*this).local_heap,
                &mut Heap::shared_trusted_allocation_space((*this).heap),
                OLD_GENERATION_STATIC.p(),
            );
            (*this).shared_trusted_lo_space = Heap::shared_trusted_lo_allocation_space((*this).heap);
        }
    }

    pub unsafe fn set_read_only_space(this: *mut Self, read_only_space: *mut ReadOnlySpace) {
        (*this).read_only_space = read_only_space;
    }

    pub unsafe fn allocate_raw_large_internal(
        this: *mut Self,
        size_in_bytes: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        let allocation_result: AllocationResult = match allocation {
            AllocationType::Young => {
                NewLargeObjectSpace::allocate_raw(Self::new_lo_space(this), (*this).local_heap, size_in_bytes, hint)
            }
            AllocationType::Old => {
                OldLargeObjectSpace::allocate_raw(Self::lo_space(this), (*this).local_heap, size_in_bytes, hint)
            }
            AllocationType::Code => {
                CodeLargeObjectSpace::allocate_raw(Self::code_lo_space(this), (*this).local_heap, size_in_bytes, hint)
            }
            AllocationType::SharedOld => {
                OldLargeObjectSpace::allocate_raw(Self::shared_lo_space(this), (*this).local_heap, size_in_bytes, hint)
            }
            AllocationType::Trusted => {
                OldLargeObjectSpace::allocate_raw(Self::trusted_lo_space(this), (*this).local_heap, size_in_bytes, hint)
            }
            AllocationType::SharedTrusted => OldLargeObjectSpace::allocate_raw(
                Self::shared_trusted_lo_space(this),
                (*this).local_heap,
                size_in_bytes,
                hint,
            ),
            AllocationType::Map | AllocationType::ReadOnly | AllocationType::SharedMap => unreachable!(),
        };
        if !allocation_result.is_failure() {
            let allocated_size = size_in_bytes;
            Heap::add_total_allocated_bytes((*this).heap, allocated_size as usize);
            Self::update_pending_large_object(this, allocation_result.to_object(), allocation);
        }
        allocation_result
    }

    pub unsafe fn update_pending_large_object(this: *mut Self, object: TaggedHeapObject, allocation: AllocationType) {
        let addr = object.address();
        AtomicBaseUsize::store(&raw mut (*this).pending_large_object.base.base, addr, MEMORY_ORDER_RELEASE);
        if matches!(allocation, AllocationType::Young) && !(*this).young_pending_allocations.is_null() {
            YoungPendingAllocations::update_large_object((*this).young_pending_allocations, addr);
        }
    }

    pub unsafe fn reset_pending_large_object(this: *mut Self) {
        AtomicBaseUsize::store(&raw mut (*this).pending_large_object.base.base, NULL_ADDRESS, MEMORY_ORDER_RELEASE);
        if !(*this).young_pending_allocations.is_null() {
            YoungPendingAllocations::remove_large_object((*this).young_pending_allocations);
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
    pub unsafe fn collect_garbage(this: *mut Self, allocation: AllocationType, gc_reason: GarbageCollectionReason) {
        if is_shared_allocation_type(allocation) {
            let isolate = Heap::isolate((*this).heap);
            if Isolate::shared_space_isolate(isolate) == isolate && LocalHeap::is_main_thread((*this).local_heap) {
                let space_to_gc = allocation_type_to_gc_space(allocation);
                Heap::collect_garbage(
                    (*this).heap,
                    space_to_gc,
                    gc_reason,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(false),
                    StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
                );
            } else {
                Heap::trigger_and_wait_for_gc_from_background_thread(
                    Isolate::heap(Isolate::shared_space_isolate(isolate)),
                    (*this).local_heap,
                    requested_gc_kind::MAJOR,
                );
            }
        } else if LocalHeap::is_main_thread((*this).local_heap) {
            // On the main thread we can directly start the GC.
            let space_to_gc = allocation_type_to_gc_space(allocation);
            Heap::collect_garbage(
                (*this).heap,
                space_to_gc,
                gc_reason,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(false),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
        } else {
            // Request GC from main thread.
            Heap::trigger_and_wait_for_gc_from_background_thread(
                (*this).heap,
                (*this).local_heap,
                requested_gc_kind::MAJOR,
            );
        }
    }

    pub unsafe fn collect_all_available_garbage(this: *mut Self, allocation: AllocationType) {
        if is_shared_allocation_type(allocation) {
            let isolate = Heap::isolate((*this).heap);
            if Isolate::shared_space_isolate(isolate) == isolate && LocalHeap::is_main_thread((*this).local_heap) {
                Heap::collect_all_available_garbage((*this).heap, GarbageCollectionReason::LastResort);
            } else {
                Heap::trigger_and_wait_for_gc_from_background_thread(
                    Isolate::heap(Isolate::shared_space_isolate(isolate)),
                    (*this).local_heap,
                    requested_gc_kind::LAST_RESORT,
                );
            }
        } else if LocalHeap::is_main_thread((*this).local_heap) {
            Heap::collect_all_available_garbage((*this).heap, GarbageCollectionReason::LastResort);
        } else {
            // Request GC from main thread.
            Heap::trigger_and_wait_for_gc_from_background_thread(
                (*this).heap,
                (*this).local_heap,
                requested_gc_kind::LAST_RESORT,
            );
        }
    }

    /// allocate_raw_with() where try_bump_pointer() didn't do.
    #[inline(never)]
    pub unsafe fn allocate_raw_or_retry(
        this: *mut Self,
        mode: AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        let result = Self::allocate_raw_allocation_type(this, size, allocation, origin, alignment, hint);
        let mut object = TaggedHeapObject::new();
        if result.to::<TaggedHeapObject, HeapObject>(&raw mut object) {
            return object;
        }
        Self::allocate_raw_slow_path(this, mode, size, allocation, origin, alignment, hint)
    }

    pub unsafe fn allocate_raw_slow_path(
        this: *mut Self,
        retry_mode: AllocationRetryMode,
        size: i32,
        allocation: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        let mut result = AllocationResult::new();
        let allocate = AllocateRawSlowPathClosure {
            result: &raw mut result,
            size,
            allocation,
            origin,
            alignment,
            hint,
            this_: this,
        };
        if matches!(retry_mode, AllocationRetryMode::LightRetry) {
            Self::retry_custom_allocate_light(
                this,
                FunctionRef::<unsafe fn(usize) -> bool>::new::<AllocateRawSlowPathClosure>(&raw const allocate),
                allocation,
                GarbageCollectionReason::AllocationFailure,
            );
        } else {
            Self::retry_custom_allocate_or_fail(
                this,
                FunctionRef::<unsafe fn(usize) -> bool>::new::<AllocateRawSlowPathClosure>(&raw const allocate),
                allocation,
                GarbageCollectionReason::AllocationFailure,
            );
        }
        let mut object = TaggedHeapObject::new();
        if result.to::<TaggedHeapObject, HeapObject>(&raw mut object) {
            return object;
        }
        TaggedHeapObject::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateRawSlowPathClosure {
    pub result: *mut AllocationResult,
    pub size: i32,
    pub allocation: AllocationType,
    pub origin: AllocationOrigin,
    pub alignment: AllocationAlignment,
    pub hint: AllocationHint,
    pub this_: *mut HeapAllocator,
}

impl AllocateRawSlowPathClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        // Initially flags on the LocalHeap are always disabled. They are only
        // active while this method is running.
        LocalHeap::set_retry_of_failed_allocation((*(*this).this_).local_heap, true);
        *(*this).result = HeapAllocator::allocate_raw_allocation_type(
            (*this).this_,
            (*this).size,
            (*this).allocation,
            (*this).origin,
            (*this).alignment,
            (*this).hint,
        );
        LocalHeap::set_retry_of_failed_allocation((*(*this).this_).local_heap, false);
        !(*(*this).result).is_failure()
    }
}

impl Call<*const AllocateRawSlowPathClosure, bool> for AllocateRawSlowPathClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { AllocateRawSlowPathClosure::call(this) }
}

impl HeapAllocator {
    /// Returns true if a large object can be resized in-place to
    /// |new_object_size|. On failure the return value is false.
    pub unsafe fn try_resize_large_object(
        this: *mut Self,
        object: TaggedHeapObject,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        if !(*V8_FLAGS.p()).resize_large_object.to_bool() {
            return false;
        }
        let mut page = std::ptr::null_mut::<LargePage>();
        if !try_cast_base_page::<LargePage, CastTraitsLargePage>(
            BasePage::from_heap_object_isolate(Heap::isolate((*this).heap), object),
            &raw mut page,
        ) {
            return false;
        }
        check_gt_2!(new_object_size, old_object_size, c"new_object_size > old_object_size");
        if !MemoryAllocator::resize_large_page(
            Heap::memory_allocator((*this).heap),
            page,
            old_object_size,
            new_object_size,
        ) {
            if (*V8_FLAGS.p()).trace_resize_large_object.to_bool() {
                Isolate::print_with_timestamp(
                    Heap::isolate((*this).heap),
                    c"resizing large object failed: allocation could not be extended\n".as_ptr(),
                    rt::va!(),
                );
            }
            return false;
        }
        let large_space = MutablePage::owner(page as *const MutablePage) as *mut LargeObjectSpace;
        LargeObjectSpace::update_accounting_after_resizing_object(large_space, old_object_size, new_object_size);
        true
    }

    /// Make all LABs iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::make_linear_allocation_area_iterable(optional_2::<
                MainAllocator,
                OptionalMoveBaseMainAllocator,
            >::arrow_mut(
                &raw mut (*this).new_space_allocator
            ));
        }
        MainAllocator::make_linear_allocation_area_iterable(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::make_linear_allocation_area_iterable(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::make_linear_allocation_area_iterable(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_space_allocator,
        ) {
            MainAllocator::make_linear_allocation_area_iterable(optional_2::<
                MainAllocator,
                OptionalMoveBaseMainAllocator,
            >::arrow_mut(
                &raw mut (*this).shared_space_allocator
            ));
        }
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_trusted_space_allocator,
        ) {
            MainAllocator::make_linear_allocation_area_iterable(optional_2::<
                MainAllocator,
                OptionalMoveBaseMainAllocator,
            >::arrow_mut(
                &raw mut (*this).shared_trusted_space_allocator
            ));
        }
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation with sticky mark bits.
    pub unsafe fn mark_linear_allocation_areas_black(this: *mut Self) {
        MainAllocator::mark_linear_allocation_area_black(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::mark_linear_allocation_area_black(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::mark_linear_allocation_area_black(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation with sticky mark bits.
    pub unsafe fn mark_shared_linear_allocation_areas_black(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_space_allocator,
        ) {
            MainAllocator::mark_linear_allocation_area_black(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).shared_space_allocator,
                ),
            );
        }
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_trusted_space_allocator,
        ) {
            MainAllocator::mark_linear_allocation_area_black(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).shared_trusted_space_allocator,
                ),
            );
        }
    }

    /// Free linear allocation areas and reset free-lists.
    pub unsafe fn free_linear_allocation_areas_and_reset_free_lists(this: *mut Self) {
        MainAllocator::free_linear_allocation_area_and_reset_free_list(optional_2::<
            MainAllocator,
            OptionalMoveBaseMainAllocator,
        >::arrow_mut(
            &raw mut (*this).old_space_allocator
        ));
        MainAllocator::free_linear_allocation_area_and_reset_free_list(optional_2::<
            MainAllocator,
            OptionalMoveBaseMainAllocator,
        >::arrow_mut(
            &raw mut (*this).trusted_space_allocator
        ));
        MainAllocator::free_linear_allocation_area_and_reset_free_list(optional_2::<
            MainAllocator,
            OptionalMoveBaseMainAllocator,
        >::arrow_mut(
            &raw mut (*this).code_space_allocator
        ));
    }

    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_space_allocator,
        ) {
            MainAllocator::free_linear_allocation_area_and_reset_free_list(optional_2::<
                MainAllocator,
                OptionalMoveBaseMainAllocator,
            >::arrow_mut(
                &raw mut (*this).shared_space_allocator
            ));
        }
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_trusted_space_allocator,
        ) {
            MainAllocator::free_linear_allocation_area_and_reset_free_list(optional_2::<
                MainAllocator,
                OptionalMoveBaseMainAllocator,
            >::arrow_mut(
                &raw mut (*this).shared_trusted_space_allocator,
            ));
        }
    }

    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn free_linear_allocation_areas(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::free_linear_allocation_area(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
            );
        }
        MainAllocator::free_linear_allocation_area(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::free_linear_allocation_area(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::free_linear_allocation_area(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_space_allocator,
        ) {
            MainAllocator::free_linear_allocation_area(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).shared_space_allocator,
                ),
            );
        }
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(
            &raw const (*this).shared_trusted_space_allocator,
        ) {
            MainAllocator::free_linear_allocation_area(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).shared_trusted_space_allocator,
                ),
            );
        }
        Self::reset_pending_large_object(this);
    }

    pub unsafe fn publish_pending_allocations(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::move_original_top_forward(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
            );
        }
        MainAllocator::move_original_top_forward(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::move_original_top_forward(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::move_original_top_forward(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
        Self::reset_pending_large_object(this);
    }

    pub unsafe fn add_allocation_observer(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::add_allocation_observer(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
                new_space_observer,
            );
        }
        if !Self::new_lo_space(this).is_null() {
            LargeObjectSpace::add_allocation_observer(
                Self::new_lo_space(this) as *mut LargeObjectSpace,
                new_space_observer,
            );
        }
        MainAllocator::add_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
            observer,
        );
        LargeObjectSpace::add_allocation_observer(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::add_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
            observer,
        );
        LargeObjectSpace::add_allocation_observer(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::add_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
            observer,
        );
        LargeObjectSpace::add_allocation_observer(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn remove_allocation_observer(
        this: *mut Self,
        observer: *mut AllocationObserver,
        new_space_observer: *mut AllocationObserver,
    ) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::remove_allocation_observer(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
                new_space_observer,
            );
        }
        if !Self::new_lo_space(this).is_null() {
            LargeObjectSpace::remove_allocation_observer(
                Self::new_lo_space(this) as *mut LargeObjectSpace,
                new_space_observer,
            );
        }
        MainAllocator::remove_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
            observer,
        );
        LargeObjectSpace::remove_allocation_observer(Self::lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::remove_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
            observer,
        );
        LargeObjectSpace::remove_allocation_observer(Self::trusted_lo_space(this) as *mut LargeObjectSpace, observer);
        MainAllocator::remove_allocation_observer(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
            observer,
        );
        LargeObjectSpace::remove_allocation_observer(Self::code_lo_space(this) as *mut LargeObjectSpace, observer);
    }

    pub unsafe fn pause_allocation_observers(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::pause_allocation_observers(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
            );
        }
        MainAllocator::pause_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::pause_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::pause_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
    }

    pub unsafe fn resume_allocation_observers(this: *mut Self) {
        if optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::to_bool_2(&raw const (*this).new_space_allocator)
        {
            MainAllocator::resume_allocation_observers(
                optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                    &raw mut (*this).new_space_allocator,
                ),
            );
        }
        MainAllocator::resume_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(&raw mut (*this).old_space_allocator),
        );
        MainAllocator::resume_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).trusted_space_allocator,
            ),
        );
        MainAllocator::resume_allocation_observers(
            optional_2::<MainAllocator, OptionalMoveBaseMainAllocator>::arrow_mut(
                &raw mut (*this).code_space_allocator,
            ),
        );
    }

    pub unsafe fn initialize_once_per_process() {
        Self::set_allocation_gc_interval((*V8_FLAGS.p()).gc_interval.to_i32());
    }

    pub unsafe fn set_allocation_gc_interval(allocation_gc_interval: i32) {
        AtomicBaseI32::store(
            &raw mut (*ALLOCATION_GC_INTERVAL.p()).base.base,
            allocation_gc_interval,
            MEMORY_ORDER_RELAXED,
        );
    }
}

pub static ALLOCATION_GC_INTERVAL: rt::Global<AtomicI32> = rt::Global::new(AtomicI32 {
    base: AtomicBaseTrue::<i32> {
        base: AtomicBaseI32 {
            __a: CxxAtomicImplI32 {
                base: __cxx_atomic_base_impl::<i32> { __a_value: -1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

impl HeapAllocator {
    /// See `allocation_timeout`.
    pub unsafe fn set_allocation_timeout(this: *mut Self, allocation_timeout: i32) {
        if allocation_timeout > 0 {
            (*this).allocation_timeout = optional::<i32>::from_v_ref(allocation_timeout);
        } else {
            OptionalDestructBaseTrue::<i32>::reset(&raw mut (*this).allocation_timeout.base.base.base.base.base.base);
        }
    }

    pub unsafe fn update_allocation_timeout(this: *mut Self) {
        if (*V8_FLAGS.p()).random_gc_interval.to_i32() > 0 {
            let new_timeout = RandomNumberGenerator::next_int_with_max(
                Isolate::fuzzer_rng(Heap::isolate((*this).heap)),
                (*V8_FLAGS.p()).random_gc_interval.to_i32(),
            )
            .wrapping_add(1);
            // Reset the allocation timeout, but make sure to allow at least a few
            // allocations after a collection. The reason for this is that we have a lot
            // of allocation sequences and we assume that a garbage collection will
            // allow the subsequent allocation attempts to go through.
            let few_allocations_headroom: i32 = 6;
            let timeout = few_allocations_headroom.max(new_timeout);
            Self::set_allocation_timeout(this, timeout);
            return;
        }
        let timeout = AtomicBaseI32::load(&raw const (*ALLOCATION_GC_INTERVAL.p()).base.base, MEMORY_ORDER_RELAXED);
        Self::set_allocation_timeout(this, timeout);
    }

    pub unsafe fn reached_allocation_timeout(this: *mut Self) -> bool {
        if Heap::always_allocate((*this).heap) || LocalHeap::is_retry_of_failed_allocation((*this).local_heap) {
            return false;
        }
        (*this).allocation_timeout = optional::<i32>::from_v_2(
            (*optional::<i32>::value_mut(&raw mut (*this).allocation_timeout)).wrapping_sub(1).max(0),
        );
        *optional::<i32>::value_mut(&raw mut (*this).allocation_timeout) <= 0
    }

    pub unsafe fn heap_for_allocation(this: *mut Self, allocation: AllocationType) -> *mut Heap {
        if is_shared_allocation_type(allocation) {
            Isolate::heap(Isolate::shared_space_isolate(Heap::isolate((*this).heap)))
        } else {
            (*this).heap
        }
    }

    pub unsafe fn retry_custom_allocate(
        this: *mut Self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        if Self::collect_garbage_and_retry_allocation(this, allocate, allocation, gc_reason) {
            return true;
        }
        // In the case of young allocations, the GCs above were minor GCs. Try "light"
        // full GCs before performing the last-resort GCs.
        if matches!(allocation, AllocationType::Young) {
            if Self::collect_garbage_and_retry_allocation(this, allocate, AllocationType::Old, gc_reason) {
                return true;
            }
        }
        // Perform last resort GC. This call will clear more caches and perform more
        // GCs. It will also enforce the heap limit if still violated.
        Self::collect_all_available_garbage(this, allocation);
        allocate.call()
    }

    pub unsafe fn retry_custom_allocate_or_fail(
        this: *mut Self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) {
        if Self::retry_custom_allocate(this, allocate, allocation, gc_reason) {
            return;
        }
        V8::fatal_process_out_of_memory(Heap::isolate((*this).heap), c"CALL_AND_RETRY_LAST".as_ptr(), HEAP_OOM.p())
    }

    pub unsafe fn retry_custom_allocate_light(
        this: *mut Self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        let result = Self::collect_garbage_and_retry_allocation(this, allocate, allocation, gc_reason);
        if result {
            return result;
        }
        if Heap::reached_heap_limit(Self::heap_for_allocation(this, allocation)) {
            Self::collect_all_available_garbage(this, allocation);
            return allocate.call();
        }
        false
    }

    /// Performs a GC and retries the allocation in a loop. The caller of this
    /// method needs to perform the heap limit check.
    pub unsafe fn collect_garbage_and_retry_allocation(
        this: *mut Self,
        allocate: FunctionRef<unsafe fn(usize) -> bool>,
        allocation: AllocationType,
        gc_reason: GarbageCollectionReason,
    ) -> bool {
        for _ in 0..2i32 {
            if !matches!(allocation, AllocationType::Young)
                && Heap::has_consecutive_ineffective_mark_compact(Self::heap_for_allocation(this, allocation))
            {
                return false;
            }
            // Skip the heap limit check in the GC. The heap limit needs to be enforced
            // by the caller.
            Self::collect_garbage(this, allocation, gc_reason);
            // As long as we are at or above the heap limit, we definitely need another
            // GC.
            if Heap::reached_heap_limit(Self::heap_for_allocation(this, allocation)) {
                continue;
            }
            if allocate.call() {
                return true;
            }
        }
        false
    }
}
