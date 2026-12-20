// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/spaces-unittest.cc

use crate::include::v8_object;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_internal::{API_TAGGED_SIZE, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorVtable,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrCompactionSpace, UniquePtrDeathTest, UniquePtrMemoryAllocator, UniquePtrOldLargeObjectSpace,
    UniquePtrOldSpace, UniquePtrPagedNewSpace, UniquePtrSemiSpaceNewSpace, UniquePtrSharedMemory,
    UniquePtrSpacesTestAllocationObserverTest, UniquePtrSpacesTestCodeRangeAddressReuseTest,
    UniquePtrSpacesTestCompactionSpaceMergeTest, UniquePtrSpacesTestComputeDiscardMemoryAreasTest,
    UniquePtrSpacesTestEagerDiscardingInCollectAllAvailableGarbageTest,
    UniquePtrSpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest,
    UniquePtrSpacesTestFreeListSelectFreeListCategoryTypeTest, UniquePtrSpacesTestInlineAllocationObserverCadenceTest,
    UniquePtrSpacesTestMemoryAllocatorTest, UniquePtrSpacesTestMutablePageTest,
    UniquePtrSpacesTestNoMemoryForNewPageTest, UniquePtrSpacesTestPagedNewSpaceTest,
    UniquePtrSpacesTestReadOnlySpaceMetricsAlignedAllocationsTest, UniquePtrSpacesTestReadOnlySpaceMetricsOnePageTest,
    UniquePtrSpacesTestReadOnlySpaceMetricsTwoPagesTest, UniquePtrSpacesTestRegress777177Test,
    UniquePtrSpacesTestRegress791582Test, UniquePtrSpacesTestSemiSpaceNewSpaceTest,
    UniquePtrSpacesTestSizeOfInitialHeapTest, UniquePtrSpacesTestTrustedSpaceNullPageTest,
    UniquePtrSpacesTestWithSmallHeapOldLargeObjectSpaceTest, UniquePtrSpacesTestWithSmallHeapOldSpaceTest,
    UniquePtrSpacesTestWriteBarriersTest, allocator, make_unique, make_unique_heap,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorMemoryRange, VectorReadOnlyPage};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    check, check_4, check_eq, check_eq_3, check_ge_2, check_gt_2, check_le, check_lt_3, check_lt_4, check_not_null,
    check_null, cmp_eq_impl_13, cmp_eq_impl_i32, cmp_eq_impl_ptr_4, cmp_eq_impl_usize_2, cmp_le_impl_usize, v8_fatal,
};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, CompactionSpaceKind, DOUBLE_SIZE,
    Executability, MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::copies::base::logging::cmp_gt_impl_i32_usize;
use crate::src::copies::base::macros::{is_aligned_i32_i32, round_up_x_i32, round_up_x_u32};
use crate::src::copies::lib::memory::{make_unique_paged_new_space, make_unique_semi_space_new_space};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::code_range::CodeRangeAddressHint;
use crate::src::heap::free_list::{CATEGORIES_MIN, FIRST_CATEGORY, FreeList, LAST_CATEGORY_STATIC, SmallBlocksMode};
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap, HeapState};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::list::List;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{CompactionSpace, DestinationHeap, OldSpace, PagedSpace, PagedSpaceBase};
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace, SealMode};
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::src::heap::spaces::{PageIteratorImpl, Space, SpaceWithLinearArea};
use crate::src::heap::sweeper::Sweeper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::{VirtualMemoryCage, get_platform_page_allocator};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::{make_unique_0_compaction_space, make_unique_0_memory_allocator};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_u32_usize, cmp_helper_le_u32_usize, cmp_helper_lt_u32_usize, cmp_helper_lt_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals, get_type_id_with_small_heap_flags_mixin,
};
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, WithHeapInternalsTest,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

// The two scopes below must live in v8::internal::heap because Heap and
// MemoryAllocator befriend them under that name (see heap.h and
// memory-allocator.h).

/// Temporarily sets a given allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMemoryAllocatorScope {
    pub isolate: *mut Isolate,
    pub old_allocator: UniquePtrMemoryAllocator,
    pub code_pages: VectorMemoryRange,
}

impl TestMemoryAllocatorScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        max_capacity: usize,
        page_allocator: *mut PageAllocator,
    ) {
        (*this).isolate = isolate;
        (*this).old_allocator = UniquePtrMemoryAllocator::new_move(&raw mut (*Isolate::heap(isolate)).memory_allocator);
        (*this).code_pages = VectorMemoryRange::new();
        // Save the code pages for restoring them later on because the constructor
        // of MemoryAllocator will change them.
        VectorMemoryRange::swap(Isolate::get_code_pages(isolate), &raw mut (*this).code_pages);
        let effective_allocator: *mut PageAllocator =
            if !page_allocator.is_null() { page_allocator } else { Isolate::page_allocator(isolate) };
        {
            rt::temp!(t, UniquePtrMemoryAllocator);
            *t.p() = make_unique_0_memory_allocator(
                isolate,
                effective_allocator,
                effective_allocator,
                IsolateGroup::memory_pool(Isolate::isolate_group(isolate)),
                max_capacity,
            );
            let a = t.live();
            UniquePtrMemoryAllocator::assign_move_unique_ptr_move(
                &raw mut (*Isolate::heap(isolate)).memory_allocator,
                a,
            );
        }
        if !page_allocator.is_null() {
            (*(*Isolate::heap(isolate)).memory_allocator.arrow()).data_page_allocator = page_allocator;
        }
    }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut MemoryAllocator {
        Heap::memory_allocator(Isolate::heap((*this).isolate))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MemoryAllocator::release_pooled_chunks_immediately(Heap::memory_allocator(Isolate::heap((*this).isolate)));
        MemoryAllocator::tear_down(Heap::memory_allocator(Isolate::heap((*this).isolate)));
        UniquePtrMemoryAllocator::swap(
            &raw mut (*Isolate::heap((*this).isolate)).memory_allocator,
            &raw mut (*this).old_allocator,
        );
        VectorMemoryRange::swap(Isolate::get_code_pages((*this).isolate), &raw mut (*this).code_pages);
        VectorMemoryRange::destroy(&raw mut (*this).code_pages);
        UniquePtrMemoryAllocator::destroy_2::<()>(&raw mut (*this).old_allocator);
    }
}

impl rt::Destroy for TestMemoryAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMemoryAllocatorScope) { TestMemoryAllocatorScope::destroy(this) }
}

/// Temporarily sets a given code page allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodePageAllocatorScope {
    pub isolate: *mut Isolate,
    pub old_code_page_allocator: *mut PageAllocator,
}

impl TestCodePageAllocatorScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, code_page_allocator: *mut PageAllocator) -> Self {
        let this = Self {
            isolate,
            old_code_page_allocator: MemoryAllocator::code_page_allocator(Heap::memory_allocator(Isolate::heap(
                isolate,
            ))),
        };
        (*Heap::memory_allocator(Isolate::heap(isolate))).code_page_allocator = code_page_allocator;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*Heap::memory_allocator(Isolate::heap((*this).isolate))).code_page_allocator = (*this).old_code_page_allocator;
    }
}

impl rt::Destroy for TestCodePageAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCodePageAllocatorScope) { TestCodePageAllocatorScope::destroy(this) }
}

pub unsafe fn allocate_unaligned(
    allocator: *mut MainAllocator,
    space: *mut SpaceWithLinearArea,
    size: i32,
) -> TaggedHeapObject {
    let allocation = MainAllocator::allocate_raw(
        allocator,
        StrongAlias::<HeapObjectSizeTag, u32>::from_move(size as u32),
        AllocationAlignment::TaggedAligned,
        AllocationOrigin::Runtime,
        AllocationHint::new(),
    );
    check!(!allocation.is_failure(), c"!allocation.IsFailure()");
    let mut filler = TaggedHeapObject::new();
    check!(allocation.to::<TaggedHeapObject, HeapObject>(&raw mut filler), c"allocation.To(&filler)");
    Heap::create_filler_object_at(
        BaseSpace::heap(&raw const (*space).base.base),
        filler.address(),
        size,
        StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
        optional::<AllocationType>::new_allocation_type(),
    );
    filler
}

pub unsafe fn allocate_unaligned_old_large_object_space(
    allocator: *mut OldLargeObjectSpace,
    space: *mut OldLargeObjectSpace,
    size: i32,
) -> TaggedHeapObject {
    let allocation = OldLargeObjectSpace::allocate_raw(
        allocator,
        Heap::main_thread_local_heap(BaseSpace::heap(space as *const BaseSpace)),
        size,
        AllocationHint::new(),
    );
    check!(!allocation.is_failure(), c"!allocation.IsFailure()");
    let mut filler = TaggedHeapObject::new();
    check!(allocation.to::<TaggedHeapObject, HeapObject>(&raw mut filler), c"allocation.To(&filler)");
    Heap::create_filler_object_at(
        BaseSpace::heap(space as *const BaseSpace),
        filler.address(),
        size,
        StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
        optional::<AllocationType>::new_allocation_type(),
    );
    filler
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Observer {
    pub base: AllocationObserver,
    pub count: i32,
}

impl Observer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size), count: 0 };
        this.base.vptr = &raw const OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, bytes_allocated: i32, addr: usize, p3: usize) {
        (*this).count = (*this).count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 { (*this).count }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserverVtable {
    pub destroy: unsafe fn(*mut Observer),
    pub delete: unsafe fn(*mut Observer),
    pub step: unsafe fn(*mut Observer, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut Observer) -> isize,
}

pub static OBSERVER_VTABLE: rt::Const<(rt::VTable<ObserverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObserverVtable {
        destroy: Observer::destroy,
        delete: |p0| unsafe {
            Observer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        step: Observer::step,
        get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
    },
},));

pub unsafe fn test_allocation_observer<T: Copy>(i_isolate: *mut Isolate, space: *mut T, allocator: *mut MainAllocator) {
    let mut observer1 = Observer::new(128);
    Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    MainAllocator::add_allocation_observer(allocator, &raw mut observer1 as *mut AllocationObserver);
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 64);
    check_eq!(Observer::count(&raw const observer1), 0, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 64);
    check_eq!(Observer::count(&raw const observer1), 1, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 136);
    check_eq!(Observer::count(&raw const observer1), 2, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 1024);
    check_eq!(Observer::count(&raw const observer1), 3, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 32);
    }
    check_eq!(Observer::count(&raw const observer1), 19, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    MainAllocator::add_allocation_observer(allocator, &raw mut observer2 as *mut AllocationObserver);
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 2048);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 1, c"observer2.count() == 1");
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 104);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 2, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    MainAllocator::remove_allocation_observer(allocator, &raw mut observer1 as *mut AllocationObserver);
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 384);
    // no more notifications.
    let _cmp = cmp_eq_impl_i32(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, v8_fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = cmp_eq_impl_i32(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, v8_fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 48);
    check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
    {
        Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(Isolate::heap(i_isolate)));
        check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
        allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 384);
        check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
        Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    }
    check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 48);
    check_eq!(Observer::count(&raw const observer2), 4, c"observer2.count() == 4");
    MainAllocator::remove_allocation_observer(allocator, &raw mut observer2 as *mut AllocationObserver);
    allocate_unaligned(allocator, space as *mut SpaceWithLinearArea, 384);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 4, c"observer2.count() == 4");
}

pub unsafe fn test_allocation_observer_old_large_object_space(
    i_isolate: *mut Isolate,
    space: *mut OldLargeObjectSpace,
    allocator: *mut OldLargeObjectSpace,
) {
    let mut observer1 = Observer::new(128);
    Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    LargeObjectSpace::add_allocation_observer(
        allocator as *mut LargeObjectSpace,
        &raw mut observer1 as *mut AllocationObserver,
    );
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    allocate_unaligned_old_large_object_space(allocator, space, 64);
    check_eq!(Observer::count(&raw const observer1), 0, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    allocate_unaligned_old_large_object_space(allocator, space, 64);
    check_eq!(Observer::count(&raw const observer1), 1, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    allocate_unaligned_old_large_object_space(allocator, space, 136);
    check_eq!(Observer::count(&raw const observer1), 2, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    allocate_unaligned_old_large_object_space(allocator, space, 1024);
    check_eq!(Observer::count(&raw const observer1), 3, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        allocate_unaligned_old_large_object_space(allocator, space, 32);
    }
    check_eq!(Observer::count(&raw const observer1), 19, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    LargeObjectSpace::add_allocation_observer(
        allocator as *mut LargeObjectSpace,
        &raw mut observer2 as *mut AllocationObserver,
    );
    allocate_unaligned_old_large_object_space(allocator, space, 2048);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 1, c"observer2.count() == 1");
    allocate_unaligned_old_large_object_space(allocator, space, 104);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 2, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    LargeObjectSpace::remove_allocation_observer(
        allocator as *mut LargeObjectSpace,
        &raw mut observer1 as *mut AllocationObserver,
    );
    allocate_unaligned_old_large_object_space(allocator, space, 384);
    // no more notifications.
    let _cmp = cmp_eq_impl_i32(Observer::count(&raw const observer1), 20);
    rt::check!(_cmp, v8_fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = cmp_eq_impl_i32(Observer::count(&raw const observer2), 3);
    rt::check!(_cmp, v8_fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    allocate_unaligned_old_large_object_space(allocator, space, 48);
    check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
    {
        Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(Isolate::heap(i_isolate)));
        check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
        allocate_unaligned_old_large_object_space(allocator, space, 384);
        check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
        Heap::free_main_thread_linear_allocation_areas(Isolate::heap(i_isolate));
    }
    check_eq!(Observer::count(&raw const observer2), 3, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    allocate_unaligned_old_large_object_space(allocator, space, 48);
    check_eq!(Observer::count(&raw const observer2), 4, c"observer2.count() == 4");
    LargeObjectSpace::remove_allocation_observer(
        allocator as *mut LargeObjectSpace,
        &raw mut observer2 as *mut AllocationObserver,
    );
    allocate_unaligned_old_large_object_space(allocator, space, 384);
    check_eq!(Observer::count(&raw const observer1), 20, c"observer1.count() == 20");
    check_eq!(Observer::count(&raw const observer2), 4, c"observer2.count() == 4");
}

pub unsafe fn verify_memory_chunk(
    isolate: *mut Isolate,
    code_page_allocator: *mut PageAllocator,
    area_size: usize,
    executable: Executability,
    space: *mut LargeObjectSpace,
) {
    let heap = Isolate::heap(isolate);
    rt::object!(
        test_allocator_scope = TestMemoryAllocatorScope::construct(
            isolate,
            Heap::max_reserved(heap),
            std::ptr::null_mut::<PageAllocator>()
        )
    );
    let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
    let _test_code_page_allocator_scope = rt::scoped(TestCodePageAllocatorScope::new(isolate, code_page_allocator));
    let page_allocator =
        MemoryAllocator::page_allocator(memory_allocator, BaseSpace::identity(space as *const BaseSpace));
    let allocatable_memory_area_offset =
        MemoryChunkLayout::object_start_offset_in_memory_chunk(BaseSpace::identity(space as *const BaseSpace));
    let memory_chunk =
        MemoryAllocator::allocate_large_page(memory_allocator, space, area_size, executable, AllocationHint::new())
            as *mut MutablePage;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_mutrtcvoid::<MutablePage>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"memory_chunk".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const memory_chunk,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                    252,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let reserved_size: usize = if matches!(executable, Executability::EXECUTABLE) {
        round_up_usize(
            allocatable_memory_area_offset.wrapping_add(round_up_usize(
                area_size,
                ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator) as isize,
            )),
            ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator) as isize,
        )
    } else {
        round_up_usize(
            allocatable_memory_area_offset.wrapping_add(area_size),
            ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator) as isize,
        )
    };
    check_eq_3!(
        BasePage::size(memory_chunk as *const BasePage),
        reserved_size,
        c"memory_chunk->size() == reserved_size"
    );
    check_lt_3!(
        BasePage::area_start(memory_chunk as *const BasePage),
        BasePage::chunk_address(memory_chunk as *const BasePage)
            .wrapping_add(BasePage::size(memory_chunk as *const BasePage)),
        c"memory_chunk->area_start() < memory_chunk->ChunkAddress() + memory_chunk->size()"
    );
    check_le!(
        BasePage::area_end(memory_chunk as *const BasePage),
        BasePage::chunk_address(memory_chunk as *const BasePage)
            .wrapping_add(BasePage::size(memory_chunk as *const BasePage)),
        c"memory_chunk->area_end() <= memory_chunk->ChunkAddress() + memory_chunk->size()"
    );
    check_eq_3!(
        BasePage::area_size(memory_chunk as *const BasePage),
        area_size,
        c"static_cast<size_t>(memory_chunk->area_size()) == area_size"
    );
    MemoryAllocator::free(memory_allocator, MemoryAllocatorFreeMode::Immediately, memory_chunk);
}

pub unsafe fn pseudorandom_area_size() -> u32 {
    *PSEUDORANDOM_AREA_SIZE_LO.p() = 18273u32
        .wrapping_mul(*PSEUDORANDOM_AREA_SIZE_LO.p() & 0xFFFFF)
        .wrapping_add(*PSEUDORANDOM_AREA_SIZE_LO.p() >> 16);
    *PSEUDORANDOM_AREA_SIZE_LO.p() & 0xFFFFF
}

pub static PSEUDORANDOM_AREA_SIZE_LO: rt::Global<u32> = rt::Global::new(2345);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSmallHeapFlagsMixin {
    pub base: Test,
    pub save_flags: SaveFlags,
}

impl WithSmallHeapFlagsMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::destroy(&raw mut (*this).save_flags);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
        FlagValue::<usize>::set(&raw mut (*V8_FLAGS.p()).max_heap_size, 20);
        // These tests use their own old/large object space, which confuses the
        // incremental marker.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        // These tests don't expect GCs caused by concurrent allocations in the
        // background thread.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSmallHeapFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithSmallHeapFlagsMixin),
    pub delete: unsafe fn(*mut WithSmallHeapFlagsMixin),
    pub set_up: unsafe fn(*mut WithSmallHeapFlagsMixin),
    pub tear_down: unsafe fn(*mut WithSmallHeapFlagsMixin),
    pub test_body: unsafe fn(*mut WithSmallHeapFlagsMixin),
    pub setup: unsafe fn(*mut WithSmallHeapFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(rt::VTable<WithSmallHeapFlagsMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithSmallHeapFlagsMixinVtable {
            destroy: WithSmallHeapFlagsMixin::destroy,
            delete: |p0| unsafe {
                WithSmallHeapFlagsMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// PageAllocator that always fails.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailingPageAllocator {
    pub base: PageAllocator,
}

impl FailingPageAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PageAllocator::new() };
        this.base.vptr = &raw const FAILING_PAGE_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PageAllocator::destroy(this as *mut PageAllocator); }

    #[inline]
    pub unsafe fn allocate_page_size(this: *mut Self) -> usize { 1024 }

    #[inline]
    pub unsafe fn commit_page_size(this: *mut Self) -> usize { 1024 }

    #[inline]
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {}

    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }

    #[inline]
    pub unsafe fn allocate_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn free_pages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn release_pages(this: *mut Self, address: *mut rt::c_void, length: usize, new_length: usize) -> bool {
        false
    }

    #[inline]
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn seal_pages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailingPageAllocatorVtable {
    pub destroy: unsafe fn(*mut FailingPageAllocator),
    pub delete: unsafe fn(*mut FailingPageAllocator),
    pub allocate_page_size: unsafe fn(*mut FailingPageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut FailingPageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut FailingPageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut FailingPageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe fn(*mut FailingPageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe fn(*mut FailingPageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe fn(*mut FailingPageAllocator, usize, *const rt::c_void) -> UniquePtrSharedMemory,
    pub can_allocate_shared_pages: unsafe fn(*mut FailingPageAllocator) -> bool,
}

pub static FAILING_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<FailingPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FailingPageAllocatorVtable {
            destroy: FailingPageAllocator::destroy,
            delete: |p0| unsafe {
                FailingPageAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate_page_size: FailingPageAllocator::allocate_page_size,
            commit_page_size: FailingPageAllocator::commit_page_size,
            set_random_mmap_seed: FailingPageAllocator::set_random_mmap_seed,
            get_random_mmap_addr: FailingPageAllocator::get_random_mmap_addr,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                FailingPageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::permission(p4))
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::allocate_pages(
                    p0 as *mut PageAllocator,
                    p1,
                    p2,
                    PageAllocatorPermission::permission(p3),
                    p4,
                )
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::resize_allocation_at(
                    p0 as *mut PageAllocator,
                    p1,
                    p2,
                    p3,
                    PageAllocatorPermission::permission(p4),
                )
            },
            free_pages: FailingPageAllocator::free_pages,
            release_pages: FailingPageAllocator::release_pages,
            set_permissions: |p0, p1, p2, p3| unsafe {
                FailingPageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::permission(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                FailingPageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::permission(p3))
            },
            discard_system_pages: |p0, p1, p2| unsafe {
                PageAllocator::discard_system_pages(p0 as *mut PageAllocator, p1, p2)
            },
            decommit_pages: FailingPageAllocator::decommit_pages,
            seal_pages: FailingPageAllocator::seal_pages,
            reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
                PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut PageAllocator, p1, p2)
            },
            allocate_shared_pages: |p0, p1, p2| unsafe {
                PageAllocator::allocate_shared_pages(p0 as *mut PageAllocator, p1, p2)
            },
            can_allocate_shared_pages: |p0| unsafe {
                PageAllocator::can_allocate_shared_pages(p0 as *mut PageAllocator)
            },
        },
    },));

/// ReadOnlySpace cannot be torn down by a destructor because the destructor
/// cannot take an argument. Since these tests create ReadOnlySpaces not attached
/// to the Heap directly, they need to be destroyed to ensure the
/// MemoryAllocator's stats are all 0 at exit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpaceScope {
    pub heap: *mut Heap,
    pub ro_space: ReadOnlySpace,
}

impl ReadOnlySpaceScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        ReadOnlySpace::construct(&raw mut (*this).ro_space, heap);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ReadOnlySpace::tear_down(&raw mut (*this).ro_space, Heap::memory_allocator((*this).heap));
        ReadOnlySpace::destroy(&raw mut (*this).ro_space);
    }

    #[inline]
    pub unsafe fn space(this: *mut Self) -> *mut ReadOnlySpace { &raw mut (*this).ro_space }
}

impl rt::Destroy for ReadOnlySpaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySpaceScope) { ReadOnlySpaceScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCompactionSpaceMergeTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestCompactionSpaceMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap =
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let old_space = Heap::old_space(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<OldSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"old_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const old_space,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        Heap::set_gc_state(heap, HeapState::MARK_COMPACT);
        rt::scoped!(
            UniquePtrCompactionSpace,
            compaction_space = make_unique_0_compaction_space(
                heap,
                AllocationSpace::OLD_SPACE,
                Executability::NOT_EXECUTABLE,
                CompactionSpaceKind::CompactionSpaceForMarkCompact,
                DestinationHeap::SameHeap
            )
        );
        rt::object!(
            allocator = MainAllocator::construct(
                heap,
                compaction_space.get() as *mut SpaceWithLinearArea,
                MainAllocator::IN_GC
            )
        );
        let mut begin = PagedSpaceBase::begin(old_space as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end(old_space as *mut PagedSpaceBase);
        while begin.ne(end) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            FreeList::evict_free_list_items(Space::free_list(old_space as *mut Space), p);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
        // Cannot loop until "Available()" since we initially have 0 bytes available
        // and would thus neither grow, nor be able to allocate an object.
        let num_objects: i32 = 10;
        let num_objects_per_page =
            PagedSpaceBase::area_size(compaction_space.arrow() as *const PagedSpaceBase) / MAX_REGULAR_HEAP_OBJECT_SIZE;
        let expected_pages: i32 = rt::div(num_objects + num_objects_per_page - 1, num_objects_per_page);
        for _ in 0..num_objects {
            let object = MainAllocator::allocate_raw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::GC,
                AllocationHint::new(),
            )
            .to_object_checked();
            Heap::create_filler_object_at(
                heap,
                object.address(),
                MAX_REGULAR_HEAP_OBJECT_SIZE,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                optional::<AllocationType>::new_allocation_type(),
            );
        }
        let pages_in_old_space = PagedSpaceBase::count_total_pages(old_space as *const PagedSpaceBase);
        let pages_in_compaction_space =
            PagedSpaceBase::count_total_pages(compaction_space.arrow() as *const PagedSpaceBase);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kExpectedPages".as_ptr(),
                c"pages_in_compaction_space".as_ptr(),
                &raw const expected_pages,
                &raw const pages_in_compaction_space,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MainAllocator::free_linear_allocation_area(allocator);
        PagedSpaceBase::merge_compaction_space(old_space as *mut PagedSpaceBase, compaction_space.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"pages_in_old_space + pages_in_compaction_space".as_ptr(),
                c"old_space->CountTotalPages()".as_ptr(),
                &pages_in_old_space.wrapping_add(pages_in_compaction_space),
                &PagedSpaceBase::count_total_pages(old_space as *const PagedSpaceBase),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        391,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        UniquePtrCompactionSpace::reset_compaction_space(
            &raw mut compaction_space,
            std::ptr::null_mut::<CompactionSpace>(),
        );
        Heap::set_gc_state(heap, HeapState::NOT_IN_GC);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestCompactionSpaceMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"CompactionSpaceMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 350);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 350), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 350), UniquePtrSpacesTestCompactionSpaceMergeTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestCompactionSpaceMergeTest>>(TestFactoryImplVtable::<SpacesTestCompactionSpaceMergeTest>::new_spaces_test_compaction_space_merge_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestCompactionSpaceMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_COMPACTION_SPACE_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCompactionSpaceMergeTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest),
    pub delete: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest),
    pub set_up: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest),
    pub tear_down: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest),
    pub test_body: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest),
    pub setup: unsafe fn(*mut SpacesTestCompactionSpaceMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_COMPACTION_SPACE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestCompactionSpaceMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestCompactionSpaceMergeTestVtable {
        destroy: SpacesTestCompactionSpaceMergeTest::destroy,
        delete: |p0| unsafe {
            SpacesTestCompactionSpaceMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestCompactionSpaceMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWriteBarriersTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestWriteBarriersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test allocates a real page in OLD_SPACE to check various flag combinaton.
        let heap =
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let old_space = Heap::old_space(heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<OldSpace>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"old_space".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const old_space,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut begin = PagedSpaceBase::begin(old_space as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end(old_space as *mut PagedSpaceBase);
        while begin.ne(end) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            FreeList::evict_free_list_items(Space::free_list(old_space as *mut Space), p);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
        Heap::set_gc_state(heap, HeapState::MARK_COMPACT);
        {
            rt::scoped!(
                UniquePtrCompactionSpace,
                compaction_space = make_unique_0_compaction_space(
                    heap,
                    AllocationSpace::OLD_SPACE,
                    Executability::NOT_EXECUTABLE,
                    CompactionSpaceKind::CompactionSpaceForMarkCompact,
                    DestinationHeap::SameHeap
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_unique_ptr_ref::<CompactionSpace>(compaction_space),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            416,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"compaction_space".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            rt::object!(
                allocator = MainAllocator::construct(
                    heap,
                    compaction_space.get() as *mut SpaceWithLinearArea,
                    MainAllocator::IN_GC
                )
            );
            let object = MainAllocator::allocate_raw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::GC,
                AllocationHint::new(),
            )
            .to_object_checked();
            Heap::create_filler_object_at(
                heap,
                object.address(),
                MAX_REGULAR_HEAP_OBJECT_SIZE,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"1".as_ptr(),
                    c"compaction_space->CountTotalPages()".as_ptr(),
                    &1,
                    &PagedSpaceBase::count_total_pages(compaction_space.arrow() as *const PagedSpaceBase),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            426,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let chunk = MemoryChunk::from_heap_object_heap_object(object);
            let metadata = MutablePage::from_heap_object(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
                object,
            );
            // Marking states.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(MemoryChunk::is_marking(chunk)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            432,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::set_flag_non_executable(metadata, MemoryChunkFlag::INCREMENTAL_MARKING);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(MemoryChunk::is_marking(chunk)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            434,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::clear_flag_non_executable(metadata, MemoryChunkFlag::INCREMENTAL_MARKING);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(MemoryChunk::is_marking(chunk)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            436,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->IsMarking()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // In young generation for TO space.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            439,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::set_flag_non_executable(metadata, MemoryChunkFlag::TO_PAGE);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            441,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::clear_flag_non_executable(metadata, MemoryChunkFlag::TO_PAGE);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            443,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // In young generation for FROM space.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            446,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::set_flag_non_executable(metadata, MemoryChunkFlag::FROM_PAGE);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            448,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            MutablePage::clear_flag_non_executable(metadata, MemoryChunkFlag::FROM_PAGE);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*chunk).in_young_generation()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                __size: 44,
                                _of: std::marker::PhantomData,
                            },
                            450,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"chunk->InYoungGeneration()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        Heap::set_gc_state(heap, HeapState::NOT_IN_GC);
    }
}

pub static SPACES_TEST_WRITE_BARRIERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_write_barriers_test_test_info() {
    *SPACES_TEST_WRITE_BARRIERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestWriteBarriersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"WriteBarriers".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 398);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 398), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 398), UniquePtrSpacesTestWriteBarriersTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestWriteBarriersTest>>(TestFactoryImplVtable::<SpacesTestWriteBarriersTest>::new_spaces_test_write_barriers_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestWriteBarriersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_WRITE_BARRIERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWriteBarriersTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestWriteBarriersTest),
    pub delete: unsafe fn(*mut SpacesTestWriteBarriersTest),
    pub set_up: unsafe fn(*mut SpacesTestWriteBarriersTest),
    pub tear_down: unsafe fn(*mut SpacesTestWriteBarriersTest),
    pub test_body: unsafe fn(*mut SpacesTestWriteBarriersTest),
    pub setup: unsafe fn(*mut SpacesTestWriteBarriersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_WRITE_BARRIERS_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestWriteBarriersTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestWriteBarriersTestVtable {
            destroy: SpacesTestWriteBarriersTest::destroy,
            delete: |p0| unsafe {
                SpacesTestWriteBarriersTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestWriteBarriersTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCodeRangeAddressReuseTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestCodeRangeAddressReuseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(hint = CodeRangeAddressHint::construct());
        let base_alignment = NormalPage::PAGE_SIZE as usize;
        // Create code ranges.
        let code_range1 = CodeRangeAddressHint::get_address_hint(hint, 100, base_alignment);
        check!(is_aligned(code_range1, base_alignment), c"IsAligned(code_range1, base_alignment)");
        let code_range2 = CodeRangeAddressHint::get_address_hint(hint, 200, base_alignment);
        check!(is_aligned(code_range2, base_alignment), c"IsAligned(code_range2, base_alignment)");
        let code_range3 = CodeRangeAddressHint::get_address_hint(hint, 100, base_alignment);
        check!(is_aligned(code_range3, base_alignment), c"IsAligned(code_range3, base_alignment)");
        // Since the addresses are random, we cannot check that they are different.

        // Free two code ranges.
        CodeRangeAddressHint::notify_freed_code_range(hint, code_range1, 100);
        CodeRangeAddressHint::notify_freed_code_range(hint, code_range2, 200);
        // The next two code ranges should reuse the freed addresses.
        let code_range4 = CodeRangeAddressHint::get_address_hint(hint, 100, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"code_range4".as_ptr(),
                c"code_range1".as_ptr(),
                &raw const code_range4,
                &raw const code_range1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let code_range5 = CodeRangeAddressHint::get_address_hint(hint, 200, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"code_range5".as_ptr(),
                c"code_range2".as_ptr(),
                &raw const code_range5,
                &raw const code_range2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Free the third code range and check address reuse.
        CodeRangeAddressHint::notify_freed_code_range(hint, code_range3, 100);
        let code_range6 = CodeRangeAddressHint::get_address_hint(hint, 100, base_alignment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"code_range6".as_ptr(),
                c"code_range3".as_ptr(),
                &raw const code_range6,
                &raw const code_range3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_code_range_address_reuse_test_test_info() {
    *SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestCodeRangeAddressReuseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"CodeRangeAddressReuse".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 455);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 455), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 455), UniquePtrSpacesTestCodeRangeAddressReuseTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestCodeRangeAddressReuseTest>>(TestFactoryImplVtable::<SpacesTestCodeRangeAddressReuseTest>::new_spaces_test_code_range_address_reuse_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestCodeRangeAddressReuseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCodeRangeAddressReuseTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest),
    pub delete: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest),
    pub set_up: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest),
    pub tear_down: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest),
    pub test_body: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest),
    pub setup: unsafe fn(*mut SpacesTestCodeRangeAddressReuseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestCodeRangeAddressReuseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestCodeRangeAddressReuseTestVtable {
        destroy: SpacesTestCodeRangeAddressReuseTest::destroy,
        delete: |p0| unsafe {
            SpacesTestCodeRangeAddressReuseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestCodeRangeAddressReuseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests that FreeList::select_free_list_category_type returns what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFreeListCategoryTypeTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestFreeListSelectFreeListCategoryTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(free_list = FreeList::construct(SmallBlocksMode::Allow));
        // Testing that all sizes below 256 bytes get assigned the correct category
        let mut size: usize = 0;
        while size <= FreeList::PRECISE_CATEGORY_MAX_SIZE {
            let mut cat = FreeList::select_free_list_category_type(free_list, size);
            if cat == 0 {
                // If cat == 0, then we make sure that |size| doesn't fit in the 2nd
                // category.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_lt_u32_usize(
                        &raw mut gtest_ar,
                        c"size".as_ptr(),
                        c"free_list.categories_min[1]".as_ptr(),
                        &raw const size,
                        &raw const (*CATEGORIES_MIN.p())[1],
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                // Otherwise, size should fit in |cat|, but not in |cat+1|.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_le_u32_usize(
                        &raw mut gtest_ar,
                        c"free_list.categories_min[cat]".as_ptr(),
                        c"size".as_ptr(),
                        (CATEGORIES_MIN.p() as *const u32).offset(cat as isize),
                        &raw const size,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                497,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_lt_u32_usize(
                        &raw mut gtest_ar,
                        c"size".as_ptr(),
                        c"free_list.categories_min[cat + 1]".as_ptr(),
                        &raw const size,
                        (CATEGORIES_MIN.p() as *const u32).offset(cat.wrapping_add(1) as isize),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                498,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            size = size.wrapping_add(1);
        }
        // Testing every size above 256 would take long time, so test only some
        // "interesting cases": picking some number in the middle of the categories,
        // as well as at the categories' bounds.
        let mut cat = FIRST_CATEGORY + 1;
        while cat <= FreeList::LAST_CATEGORY {
            {
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    sizes = VectorElementOfImplCorpusTypeAllocator::new()
                );
                // Adding size less than this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    (*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize)).wrapping_sub(8) as usize,
                );
                // Adding size equal to this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    *(CATEGORIES_MIN.p() as *const u32).offset(cat as isize) as usize,
                );
                // Adding size greater than this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    (*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize)).wrapping_add(8) as usize,
                );
                // Adding size between this category's minimum and the next category
                if cat != FreeList::LAST_CATEGORY {
                    VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                        &raw mut sizes,
                        ((*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize))
                            .wrapping_add(*(CATEGORIES_MIN.p() as *const u32).offset((cat + 1) as isize))
                            / 2) as usize,
                    );
                }
                for size in rt::values(
                    VectorElementOfImplCorpusTypeAllocator::begin(&raw mut sizes).__i,
                    VectorElementOfImplCorpusTypeAllocator::end(&raw mut sizes).__i,
                ) {
                    let selected = FreeList::select_free_list_category_type(free_list, size);
                    if selected == FreeList::LAST_CATEGORY {
                        // If selected == last_category, then we make sure that |size| indeeds
                        // fits in the last category.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_le_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size".as_ptr(),
                                (CATEGORIES_MIN.p() as *const u32).offset(selected as isize),
                                &raw const size,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        526,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        // Otherwise, size should fit in |selected|, but not in |selected+1|.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_le_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size".as_ptr(),
                                (CATEGORIES_MIN.p() as *const u32).offset(selected as isize),
                                &raw const size,
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        529,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_lt_u32_usize(
                                &raw mut gtest_ar,
                                c"size".as_ptr(),
                                c"free_list.categories_min[selected + 1]".as_ptr(),
                                &raw const size,
                                (CATEGORIES_MIN.p() as *const u32).offset(selected.wrapping_add(1) as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        530,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                }
            }
            cat += 1;
        }
    }
}

pub static SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_free_list_select_free_list_category_type_test_test_info() {
    *SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestFreeListSelectFreeListCategoryTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"FreeListSelectFreeListCategoryType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 485);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 485), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 485), UniquePtrSpacesTestFreeListSelectFreeListCategoryTypeTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestFreeListSelectFreeListCategoryTypeTest>>(TestFactoryImplVtable::<SpacesTestFreeListSelectFreeListCategoryTypeTest>::new_spaces_test_free_list_select_free_list_category_type_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestFreeListSelectFreeListCategoryTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests that FreeList::select_free_list_category_type returns what it should.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFreeListCategoryTypeTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest),
    pub delete: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest),
    pub set_up: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest),
    pub tear_down: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest),
    pub test_body: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest),
    pub setup: unsafe fn(*mut SpacesTestFreeListSelectFreeListCategoryTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestFreeListSelectFreeListCategoryTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestFreeListSelectFreeListCategoryTypeTestVtable {
        destroy: SpacesTestFreeListSelectFreeListCategoryTypeTest::destroy,
        delete: |p0| unsafe {
            SpacesTestFreeListSelectFreeListCategoryTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestFreeListSelectFreeListCategoryTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests that
/// FreeList::select_fast_allocation_free_list_category_type returns
/// what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(free_list = FreeList::construct(SmallBlocksMode::Allow));
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            {
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    sizes = VectorElementOfImplCorpusTypeAllocator::new()
                );
                // Adding size less than this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    (*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize)).wrapping_sub(8) as usize,
                );
                // Adding size equal to this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    *(CATEGORIES_MIN.p() as *const u32).offset(cat as isize) as usize,
                );
                // Adding size greater than this category's minimum
                VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                    &raw mut sizes,
                    (*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize)).wrapping_add(8) as usize,
                );
                // Adding size between this category's minimum and the next category
                if cat != FreeList::LAST_CATEGORY {
                    VectorElementOfImplCorpusTypeAllocator::push_back_move_usize(
                        &raw mut sizes,
                        ((*(CATEGORIES_MIN.p() as *const u32).offset(cat as isize))
                            .wrapping_add(*(CATEGORIES_MIN.p() as *const u32).offset((cat + 1) as isize))
                            / 2) as usize,
                    );
                }
                for size in rt::values(
                    VectorElementOfImplCorpusTypeAllocator::begin(&raw mut sizes).__i,
                    VectorElementOfImplCorpusTypeAllocator::end(&raw mut sizes).__i,
                ) {
                    let selected = FreeList::select_fast_allocation_free_list_category_type(free_list, size);
                    if size <= FreeList::TINY_OBJECT_MAX_SIZE {
                        // For tiny objects, the first category of the fast path should be
                        // chosen.
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(
                                        selected == FreeList::FAST_PATH_FIRST_CATEGORY
                                    ),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::NonFatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                            __size: 44,
                                            _of: std::marker::PhantomData,
                                        },
                                        563,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"selected == FreeList::kFastPathFirstCategory".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                    } else if size >= ((*CATEGORIES_MIN.p())[23] as usize).wrapping_sub(FreeList::FAST_PATH_OFFSET) {
                        // For objects close to the minimum of the last category, the last
                        // category is chosen.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<i32, i32>(
                                &raw mut gtest_ar,
                                c"selected".as_ptr(),
                                c"FreeList::kLastCategory".as_ptr(),
                                &raw const selected,
                                LAST_CATEGORY_STATIC.p(),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        568,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    } else {
                        // For other objects, the chosen category must satisfy that its minimum
                        // is at least |size|+1.85k.
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_ge_u32_usize(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected]".as_ptr(),
                                c"size + FreeList::kFastPathOffset".as_ptr(),
                                (CATEGORIES_MIN.p() as *const u32).offset(selected as isize),
                                &size.wrapping_add(FreeList::FAST_PATH_OFFSET),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        573,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                        // And the smaller categoriy's minimum is less than |size|+1.85k
                        // (otherwise it would have been chosen instead).
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            cmp_helper_lt_usize_u32(
                                &raw mut gtest_ar,
                                c"free_list.categories_min[selected - 1]".as_ptr(),
                                c"size + FreeList::kFastPathOffset".as_ptr(),
                                (CATEGORIES_MIN.p() as *const u32).offset(selected.wrapping_sub(1) as isize),
                                &size.wrapping_add(FreeList::FAST_PATH_OFFSET),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct(
                                        t_2.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                                        577,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_2.live(), a);
                                }
                            }
                        }
                    }
                }
            }
            cat += 1;
        }
    }
}

pub static SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_free_list_select_fast_allocation_free_list_category_type_test_test_info() {
    *SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"FreeListSelectFastAllocationFreeListCategoryType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 539);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 539), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 539), UniquePtrSpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest>>(TestFactoryImplVtable::<SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest>::new_spaces_test_free_list_select_fast_allocation_free_list_category_type_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests that
        // FreeList::select_fast_allocation_free_list_category_type returns
        // what it should.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest),
    pub delete: unsafe fn(*mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest),
    pub set_up: unsafe fn(*mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest),
    pub tear_down: unsafe fn(*mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest),
    pub test_body: unsafe fn(*mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest),
    pub setup: unsafe fn(
        *mut SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTestVtable {
        destroy: SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest::destroy,
        delete: |p0| unsafe {
            SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestAllocationObserverTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestAllocationObserverTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        test_allocation_observer::<NewSpace>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            Heap::new_space(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )),
            HeapAllocator::new_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )))),
        );
        // Old space is used but the code path is shared for all
        // classes inheriting from PagedSpace.
        test_allocation_observer::<PagedSpace>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            Heap::old_space(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )) as *mut PagedSpace,
            HeapAllocator::old_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )))),
        );
        test_allocation_observer_old_large_object_space(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
            Heap::lo_space(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )),
            Heap::lo_space(Isolate::heap(
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ),
            )),
        );
    }
}

pub static SPACES_TEST_ALLOCATION_OBSERVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_allocation_observer_test_test_info() {
    *SPACES_TEST_ALLOCATION_OBSERVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestAllocationObserverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"AllocationObserver".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 583);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 583), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 583), UniquePtrSpacesTestAllocationObserverTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestAllocationObserverTest>>(TestFactoryImplVtable::<SpacesTestAllocationObserverTest>::new_spaces_test_allocation_observer_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestAllocationObserverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_ALLOCATION_OBSERVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestAllocationObserverTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestAllocationObserverTest),
    pub delete: unsafe fn(*mut SpacesTestAllocationObserverTest),
    pub set_up: unsafe fn(*mut SpacesTestAllocationObserverTest),
    pub tear_down: unsafe fn(*mut SpacesTestAllocationObserverTest),
    pub test_body: unsafe fn(*mut SpacesTestAllocationObserverTest),
    pub setup: unsafe fn(*mut SpacesTestAllocationObserverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_ALLOCATION_OBSERVER_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestAllocationObserverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestAllocationObserverTestVtable {
        destroy: SpacesTestAllocationObserverTest::destroy,
        delete: |p0| unsafe {
            SpacesTestAllocationObserverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestAllocationObserverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestInlineAllocationObserverCadenceTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestInlineAllocationObserverCadenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        // Clear out any pre-existing garbage to make the test consistent
        // across snapshot/no-snapshot builds.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_major_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let new_space_allocator =
            HeapAllocator::new_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ))));
        let mut observer1 = Observer::new(512);
        MainAllocator::add_allocation_observer(new_space_allocator, &raw mut observer1 as *mut AllocationObserver);
        let mut observer2 = Observer::new(576);
        MainAllocator::add_allocation_observer(new_space_allocator, &raw mut observer2 as *mut AllocationObserver);
        for _ in 0..512i32 {
            allocate_unaligned(
                new_space_allocator,
                Heap::new_space(Isolate::heap(
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                    ),
                )) as *mut SpaceWithLinearArea,
                32,
            );
        }
        MainAllocator::remove_allocation_observer(new_space_allocator, &raw mut observer1 as *mut AllocationObserver);
        MainAllocator::remove_allocation_observer(new_space_allocator, &raw mut observer2 as *mut AllocationObserver);
        check_eq!(Observer::count(&raw const observer1), 32, c"observer1.count() == 32");
        check_eq!(Observer::count(&raw const observer2), 28, c"observer2.count() == 28");
    }
}

pub static SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_inline_allocation_observer_cadence_test_test_info() {
    *SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestInlineAllocationObserverCadenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"InlineAllocationObserverCadence".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 600);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 600), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 600), UniquePtrSpacesTestInlineAllocationObserverCadenceTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestInlineAllocationObserverCadenceTest>>(TestFactoryImplVtable::<SpacesTestInlineAllocationObserverCadenceTest>::new_spaces_test_inline_allocation_observer_cadence_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestInlineAllocationObserverCadenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestInlineAllocationObserverCadenceTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest),
    pub delete: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest),
    pub set_up: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest),
    pub tear_down: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest),
    pub test_body: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest),
    pub setup: unsafe fn(*mut SpacesTestInlineAllocationObserverCadenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestInlineAllocationObserverCadenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestInlineAllocationObserverCadenceTestVtable {
        destroy: SpacesTestInlineAllocationObserverCadenceTest::destroy,
        delete: |p0| unsafe {
            SpacesTestInlineAllocationObserverCadenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestInlineAllocationObserverCadenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestTrustedSpaceNullPageTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestTrustedSpaceNullPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // Trusted space should have a reserved, inaccessible area at the start to
        // mitigate (compressed) nullptr dereference bugs.

        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        let trusted_space_base =
            IsolateGroup::get_trusted_ptr_compr_cage_base(Isolate::isolate_group(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            )));
        let size_of_reserved_area = (1 * MB) as usize;
        // Test that no objects are allocated in the reserved area.
        let trusted_space_allocator =
            HeapAllocator::trusted_space_allocator(Heap::allocator(Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ))));
        for _ in 0..64i32 {
            let allocation = allocate_unaligned(
                trusted_space_allocator,
                Heap::trusted_space(Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithCppHeap,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                ))) as *mut SpaceWithLinearArea,
                32,
            );
            check_ge_2!(allocation.address(), trusted_space_base, c"allocation.address() >= trusted_space_base");
            let offset = allocation.address().wrapping_sub(trusted_space_base);
            check_gt_2!(offset, size_of_reserved_area, c"offset > size_of_reserved_area");
        }
        // Test that the reserved area is inaccessible.
        let read_byte_at = SpacesTestTrustedSpaceNullPageTestTestBodyClosure { _empty: 0 };
        let mut buf: u8 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"buf += ReadByteAt(trusted_space_base)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        655,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                buf = buf.wrapping_add(SpacesTestTrustedSpaceNullPageTestTestBodyClosure::call(
                                    &raw const read_byte_at,
                                    trusted_space_base,
                                ));
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        655,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"buf += ReadByteAt(trusted_space_base + size_of_reserved_area - 1)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        657,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                buf = buf.wrapping_add(SpacesTestTrustedSpaceNullPageTestTestBodyClosure::call(
                                    &raw const read_byte_at,
                                    trusted_space_base.wrapping_add(size_of_reserved_area).wrapping_sub(1),
                                ));
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        657,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
        // Mostly just to prevent the compiler from optimizing away the memory loads.
        let _cmp = cmp_eq_impl_u8_3(buf, 0);
        rt::check!(_cmp, v8_fatal, c"buf == 0");
    }
}

pub static SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_trusted_space_null_page_test_test_info() {
    *SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestTrustedSpaceNullPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"TrustedSpaceNullPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 629);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 629), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 629), UniquePtrSpacesTestTrustedSpaceNullPageTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestTrustedSpaceNullPageTest>>(TestFactoryImplVtable::<SpacesTestTrustedSpaceNullPageTest>::new_spaces_test_trusted_space_null_page_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestTrustedSpaceNullPageTestTestBodyClosure {
    pub _empty: u8,
}

impl SpacesTestTrustedSpaceNullPageTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, address: usize) -> u8 { rt::load_volatile(address as *mut u8) }
}

impl SpacesTestTrustedSpaceNullPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestTrustedSpaceNullPageTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest),
    pub delete: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest),
    pub set_up: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest),
    pub tear_down: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest),
    pub test_body: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest),
    pub setup: unsafe fn(*mut SpacesTestTrustedSpaceNullPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestTrustedSpaceNullPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestTrustedSpaceNullPageTestVtable {
        destroy: SpacesTestTrustedSpaceNullPageTest::destroy,
        delete: |p0| unsafe {
            SpacesTestTrustedSpaceNullPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestTrustedSpaceNullPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMutablePageTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestMutablePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        rt::object!(safepoint = IsolateSafepointScope::construct(heap));
        let page_allocator = get_platform_page_allocator();
        let mut area_size: usize = 0;
        for _ in 0..100i32 {
            area_size = round_up_x_u32(
                pseudorandom_area_size(),
                ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator) as isize,
            ) as usize;
            let code_range_size = (32 * MB) as usize;
            // When the sandbox is enabled, the code assumes that there's only a single
            // code range for easy metadata lookup, so use the process wide code range
            // in this case.
            let code_range = IsolateGroup::ensure_code_range(IsolateGroup::current(), code_range_size);
            let bounded_page_allocator = VirtualMemoryCage::page_allocator(code_range as *const VirtualMemoryCage);
            verify_memory_chunk(
                isolate,
                bounded_page_allocator as *mut PageAllocator,
                area_size,
                Executability::EXECUTABLE,
                Heap::code_lo_space(heap) as *mut LargeObjectSpace,
            );
            verify_memory_chunk(
                isolate,
                bounded_page_allocator as *mut PageAllocator,
                area_size,
                Executability::NOT_EXECUTABLE,
                Heap::lo_space(heap) as *mut LargeObjectSpace,
            );
        }
    }
}

pub static SPACES_TEST_MUTABLE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_mutable_page_test_test_info() {
    *SPACES_TEST_MUTABLE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestMutablePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"MutablePage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 663);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 663), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 663), UniquePtrSpacesTestMutablePageTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestMutablePageTest>>(TestFactoryImplVtable::<SpacesTestMutablePageTest>::new_spaces_test_mutable_page_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestMutablePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_MUTABLE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMutablePageTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestMutablePageTest),
    pub delete: unsafe fn(*mut SpacesTestMutablePageTest),
    pub set_up: unsafe fn(*mut SpacesTestMutablePageTest),
    pub tear_down: unsafe fn(*mut SpacesTestMutablePageTest),
    pub test_body: unsafe fn(*mut SpacesTestMutablePageTest),
    pub setup: unsafe fn(*mut SpacesTestMutablePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_MUTABLE_PAGE_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestMutablePageTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestMutablePageTestVtable {
            destroy: SpacesTestMutablePageTest::destroy,
            delete: |p0| unsafe {
                SpacesTestMutablePageTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestMutablePageTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMemoryAllocatorTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestMemoryAllocatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(
                isolate,
                Heap::max_reserved(heap),
                std::ptr::null_mut::<PageAllocator>()
            )
        );
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut total_pages: i32 = 0;
        rt::object!(faked_space = OldSpace::construct(heap));
        check!(PagedSpaceBase::first_page(faked_space as *mut PagedSpaceBase).is_null(), c"!faked_space.first_page()");
        check!(PagedSpaceBase::last_page(faked_space as *mut PagedSpaceBase).is_null(), c"!faked_space.last_page()");
        let first_page = MemoryAllocator::allocate_page(
            memory_allocator,
            AllocationMode::Regular,
            faked_space as *mut Space,
            Executability::NOT_EXECUTABLE,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<NormalPage>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"first_page".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const first_page,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        List::<MutablePage>::push_back(
            Space::memory_chunk_list(faked_space as *mut Space),
            first_page as *mut MutablePage,
        );
        check_null!(NormalPage::next_page(first_page), c"(first_page->next_page()) == nullptr");
        total_pages = total_pages.wrapping_add(1);
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = cmp_eq_impl_ptr_4::<Space, OldSpace>(MutablePage::owner(p as *const MutablePage), faked_space);
            rt::check!(_cmp, v8_fatal, c"p->owner() == &faked_space");
            p = NormalPage::next_page(p);
        }
        // Again, we should get n or n - 1 pages.
        let other = MemoryAllocator::allocate_page(
            memory_allocator,
            AllocationMode::Regular,
            faked_space as *mut Space,
            Executability::NOT_EXECUTABLE,
        );
        total_pages = total_pages.wrapping_add(1);
        List::<MutablePage>::push_back(Space::memory_chunk_list(faked_space as *mut Space), other as *mut MutablePage);
        let mut page_count: i32 = 0;
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = cmp_eq_impl_ptr_4::<Space, OldSpace>(MutablePage::owner(p as *const MutablePage), faked_space);
            rt::check!(_cmp, v8_fatal, c"p->owner() == &faked_space");
            page_count = page_count.wrapping_add(1);
            p = NormalPage::next_page(p);
        }
        check_eq!(total_pages, page_count, c"total_pages == page_count");
        let second_page = NormalPage::next_page(first_page);
        check_not_null!(second_page, c"(second_page) != nullptr");
        // OldSpace's destructor will tear down the space and free up all pages.
    }
}

pub static SPACES_TEST_MEMORY_ALLOCATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_memory_allocator_test_test_info() {
    *SPACES_TEST_MEMORY_ALLOCATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestMemoryAllocatorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"MemoryAllocator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 724);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 724), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 724), UniquePtrSpacesTestMemoryAllocatorTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestMemoryAllocatorTest>>(TestFactoryImplVtable::<SpacesTestMemoryAllocatorTest>::new_spaces_test_memory_allocator_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestMemoryAllocatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_MEMORY_ALLOCATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMemoryAllocatorTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestMemoryAllocatorTest),
    pub delete: unsafe fn(*mut SpacesTestMemoryAllocatorTest),
    pub set_up: unsafe fn(*mut SpacesTestMemoryAllocatorTest),
    pub tear_down: unsafe fn(*mut SpacesTestMemoryAllocatorTest),
    pub test_body: unsafe fn(*mut SpacesTestMemoryAllocatorTest),
    pub setup: unsafe fn(*mut SpacesTestMemoryAllocatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_MEMORY_ALLOCATOR_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestMemoryAllocatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestMemoryAllocatorTestVtable {
            destroy: SpacesTestMemoryAllocatorTest::destroy,
            delete: |p0| unsafe {
                SpacesTestMemoryAllocatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestMemoryAllocatorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestComputeDiscardMemoryAreasTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestComputeDiscardMemoryAreasTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_size = MemoryAllocator::get_commit_page_size() as usize;
        let mut discard_area = Sweeper::compute_discard_memory_area(0, 0);
        check!(!optional::<AddressRegion>::to_bool_2(&raw const discard_area), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(0, page_size);
        let _cmp =
            cmp_eq_impl_13::<usize, i32>((*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).begin(), 0);
        rt::check!(_cmp, v8_fatal, c"discard_area->begin() == 0");
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).size(),
            page_size,
            c"discard_area->size() == page_size"
        );
        discard_area = Sweeper::compute_discard_memory_area(page_size, 2usize.wrapping_mul(page_size));
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).begin(),
            page_size,
            c"discard_area->begin() == page_size"
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).size(),
            page_size,
            c"discard_area->size() == page_size"
        );
        discard_area = Sweeper::compute_discard_memory_area(
            page_size.wrapping_sub(TAGGED_SIZE as usize),
            2usize.wrapping_mul(page_size),
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).begin(),
            page_size,
            c"discard_area->begin() == page_size"
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).size(),
            page_size,
            c"discard_area->size() == page_size"
        );
        discard_area = Sweeper::compute_discard_memory_area(
            page_size,
            2usize.wrapping_mul(page_size).wrapping_add(TAGGED_SIZE as usize),
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).begin(),
            page_size,
            c"discard_area->begin() == page_size"
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).size(),
            page_size,
            c"discard_area->size() == page_size"
        );
        discard_area = Sweeper::compute_discard_memory_area(page_size, page_size);
        check!(!optional::<AddressRegion>::to_bool_2(&raw const discard_area), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_add(page_size / 2));
        check!(!optional::<AddressRegion>::to_bool_2(&raw const discard_area), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_add(page_size / 4));
        check!(!optional::<AddressRegion>::to_bool_2(&raw const discard_area), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_mul(3));
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).begin(),
            page_size,
            c"discard_area->begin() == page_size"
        );
        check_eq_3!(
            (*optional::<AddressRegion>::arrow_mut(&raw mut discard_area)).size(),
            page_size.wrapping_mul(2),
            c"discard_area->size() == page_size * 2"
        );
    }
}

pub static SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_compute_discard_memory_areas_test_test_info() {
    *SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestComputeDiscardMemoryAreasTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ComputeDiscardMemoryAreas".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 765);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 765), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 765), UniquePtrSpacesTestComputeDiscardMemoryAreasTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestComputeDiscardMemoryAreasTest>>(TestFactoryImplVtable::<SpacesTestComputeDiscardMemoryAreasTest>::new_spaces_test_compute_discard_memory_areas_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestComputeDiscardMemoryAreasTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestComputeDiscardMemoryAreasTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest),
    pub delete: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest),
    pub set_up: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest),
    pub tear_down: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest),
    pub test_body: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest),
    pub setup: unsafe fn(*mut SpacesTestComputeDiscardMemoryAreasTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestComputeDiscardMemoryAreasTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestComputeDiscardMemoryAreasTestVtable {
        destroy: SpacesTestComputeDiscardMemoryAreasTest::destroy,
        delete: |p0| unsafe {
            SpacesTestComputeDiscardMemoryAreasTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestComputeDiscardMemoryAreasTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestSemiSpaceNewSpaceTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestSemiSpaceNewSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(
                isolate,
                Heap::max_reserved(heap),
                std::ptr::null_mut::<PageAllocator>()
            )
        );
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(
            UniquePtrSemiSpaceNewSpace,
            new_space = make_unique_semi_space_new_space(
                heap,
                Heap::initial_semi_space_size(heap),
                Heap::initial_semi_space_size(heap),
                Heap::initial_semi_space_size(heap)
            )
        );
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                Heap::main_thread_local_heap(heap),
                new_space.get() as *mut SpaceWithLinearArea,
                MainAllocator::NEW_GENERATION,
                &raw mut allocation_info
            )
        );
        check_4!(SemiSpaceNewSpace::maximum_capacity(new_space.arrow()), c"new_space->MaximumCapacity()");
        let mut successful_allocations: usize = 0;
        while SemiSpaceNewSpace::available(new_space.arrow()) >= MAX_REGULAR_HEAP_OBJECT_SIZE as usize {
            let allocation = MainAllocator::allocate_raw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
            check!(SemiSpaceNewSpace::contains(new_space.arrow(), ho), c"new_space->Contains(ho)");
        }
        check_lt_4!(0, successful_allocations, c"0 < successful_allocations");
        UniquePtrSemiSpaceNewSpace::reset_semi_space_new_space(
            &raw mut new_space,
            std::ptr::null_mut::<SemiSpaceNewSpace>(),
        );
        MemoryAllocator::release_pooled_chunks_immediately(memory_allocator);
    }
}

pub static SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_semi_space_new_space_test_test_info() {
    *SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestSemiSpaceNewSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"SemiSpaceNewSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 807);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 807), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 807), UniquePtrSpacesTestSemiSpaceNewSpaceTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestSemiSpaceNewSpaceTest>>(TestFactoryImplVtable::<SpacesTestSemiSpaceNewSpaceTest>::new_spaces_test_semi_space_new_space_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestSemiSpaceNewSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestSemiSpaceNewSpaceTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest),
    pub delete: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest),
    pub set_up: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest),
    pub tear_down: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest),
    pub test_body: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest),
    pub setup: unsafe fn(*mut SpacesTestSemiSpaceNewSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestSemiSpaceNewSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestSemiSpaceNewSpaceTestVtable {
        destroy: SpacesTestSemiSpaceNewSpaceTest::destroy,
        delete: |p0| unsafe {
            SpacesTestSemiSpaceNewSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestSemiSpaceNewSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestPagedNewSpaceTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestPagedNewSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(
                isolate,
                Heap::max_reserved(heap),
                std::ptr::null_mut::<PageAllocator>()
            )
        );
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(
            UniquePtrPagedNewSpace,
            new_space = make_unique_paged_new_space(
                heap,
                Heap::initial_semi_space_size(heap),
                Heap::initial_semi_space_size(heap),
                Heap::initial_semi_space_size(heap)
            )
        );
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                Heap::main_thread_local_heap(heap),
                new_space.get() as *mut SpaceWithLinearArea,
                MainAllocator::NEW_GENERATION,
                &raw mut allocation_info
            )
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::grow_new_space_to_maximum_capacity(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = MainAllocator::allocate_raw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
            check!(PagedNewSpace::contains(new_space.arrow(), ho), c"new_space->Contains(ho)");
        }
        check_lt_4!(0, successful_allocations, c"0 < successful_allocations");
        UniquePtrPagedNewSpace::reset_paged_new_space(&raw mut new_space, std::ptr::null_mut::<PagedNewSpace>());
        MemoryAllocator::release_pooled_chunks_immediately(memory_allocator);
    }
}

pub static SPACES_TEST_PAGED_NEW_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_paged_new_space_test_test_info() {
    *SPACES_TEST_PAGED_NEW_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestPagedNewSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"PagedNewSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 839);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 839), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 839), UniquePtrSpacesTestPagedNewSpaceTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestPagedNewSpaceTest>>(TestFactoryImplVtable::<SpacesTestPagedNewSpaceTest>::new_spaces_test_paged_new_space_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestPagedNewSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_PAGED_NEW_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestPagedNewSpaceTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestPagedNewSpaceTest),
    pub delete: unsafe fn(*mut SpacesTestPagedNewSpaceTest),
    pub set_up: unsafe fn(*mut SpacesTestPagedNewSpaceTest),
    pub tear_down: unsafe fn(*mut SpacesTestPagedNewSpaceTest),
    pub test_body: unsafe fn(*mut SpacesTestPagedNewSpaceTest),
    pub setup: unsafe fn(*mut SpacesTestPagedNewSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_PAGED_NEW_SPACE_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestPagedNewSpaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestPagedNewSpaceTestVtable {
            destroy: SpacesTestPagedNewSpaceTest::destroy,
            delete: |p0| unsafe {
                SpacesTestPagedNewSpaceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestPagedNewSpaceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldSpaceTest {
    pub base: WithHeapInternalsTest,
}

impl SpacesTestWithSmallHeapOldSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
            >,
        );
        let heap = Isolate::heap(isolate);
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(
                isolate,
                Heap::max_reserved(heap),
                std::ptr::null_mut::<PageAllocator>()
            )
        );
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(UniquePtrOldSpace, old_space = make_unique_heap::<OldSpace>(heap));
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                Heap::main_thread_local_heap(heap),
                old_space.get() as *mut SpaceWithLinearArea,
                MainAllocator::OLD_GENERATION,
                &raw mut allocation_info
            )
        );
        let obj_size = MAX_REGULAR_HEAP_OBJECT_SIZE;
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = MainAllocator::allocate_raw(
                allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(obj_size as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
            check!(
                PagedSpaceBase::contains(
                    old_space.arrow() as *const PagedSpaceBase,
                    TaggedObject::from_tagged_impl(ho.base)
                ),
                c"old_space->Contains(ho)"
            );
        }
        check_lt_4!(0, successful_allocations, c"0 < successful_allocations");
    }
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_with_small_heap_old_space_test_test_info() {
    *SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestWithSmallHeapOldSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTestWithSmallHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OldSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    872,
                );
                t_2.live()
            },
            get_type_id_with_small_heap_flags_mixin(),
            SuiteApiResolver::<WithHeapInternalsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                872,
            ),
            SuiteApiResolver::<WithHeapInternalsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                872,
            ),
            UniquePtrSpacesTestWithSmallHeapOldSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestWithSmallHeapOldSpaceTest>>(TestFactoryImplVtable::<SpacesTestWithSmallHeapOldSpaceTest>::new_spaces_test_with_small_heap_old_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTestWithSmallHeapOldSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTest::construct(this as *mut WithHeapInternalsTest);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapInternalsTest::destroy(this as *mut WithHeapInternalsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldSpaceTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest),
    pub delete: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest),
    pub set_up: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest),
    pub tear_down: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest),
    pub test_body: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest),
    pub setup: unsafe fn(*mut SpacesTestWithSmallHeapOldSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestWithSmallHeapOldSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestWithSmallHeapOldSpaceTestVtable {
        destroy: SpacesTestWithSmallHeapOldSpaceTest::destroy,
        delete: |p0| unsafe {
            SpacesTestWithSmallHeapOldSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestWithSmallHeapOldSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    pub base: WithHeapInternalsTest,
}

impl SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
            >,
        );
        let heap = Isolate::heap(isolate);
        rt::scoped!(UniquePtrOldLargeObjectSpace, lo = make_unique_heap::<OldLargeObjectSpace>(heap));
        // Handles must not outlive the detached space they point into.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lo_size = NormalPage::PAGE_SIZE;
        let map = <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_double_array_map());
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = OldLargeObjectSpace::allocate_raw(
                lo.arrow(),
                Heap::main_thread_local_heap(heap),
                lo_size,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            check!(is_heap_object(obj), c"IsHeapObject(obj)");
            let ho = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj);
            check!(LargeObjectSpace::contains(lo.arrow() as *const LargeObjectSpace, ho), c"lo->Contains(ho)");
            check_eq!(
                0,
                MainAllocator::get_fill_to_align(ho.address(), AllocationAlignment::TaggedAligned),
                c"0 == MainAllocator::GetFillToAlign(ho.address(), kTaggedAligned)"
            );
            // All large objects have the same alignment because they start at the
            // same offset within a page. Fixed double arrays have the most strict
            // alignment requirements.
            check_eq!(0, MainAllocator::get_fill_to_align(ho.address(), HeapObject::required_alignment(BaseSpace::identity(lo.arrow() as *const BaseSpace), map)), c"0 == MainAllocator::GetFillToAlign( ho.address(), HeapObject::RequiredAlignment(lo->identity(), map))");
            DirectHandle::<HeapObject>::with_object_heap_object(ho, isolate);
        }
        check_lt_4!(0, successful_allocations, c"0 < successful_allocations");
        check!(!LargeObjectSpace::is_empty(lo.arrow() as *const LargeObjectSpace), c"!lo->IsEmpty()");
        check!(
            OldLargeObjectSpace::allocate_raw(
                lo.arrow(),
                Heap::main_thread_local_heap(heap),
                lo_size,
                AllocationHint::new()
            )
            .is_failure(),
            c"lo->AllocateRaw(heap->main_thread_local_heap(), lo_size, AllocationHint()) .IsFailure()"
        );
    }
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_with_small_heap_old_large_object_space_test_test_info() {
    *SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestWithSmallHeapOldLargeObjectSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTestWithSmallHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OldLargeObjectSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    898,
                );
                t_2.live()
            },
            get_type_id_with_small_heap_flags_mixin(),
            SuiteApiResolver::<WithHeapInternalsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                898,
            ),
            SuiteApiResolver::<WithHeapInternalsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                898,
            ),
            UniquePtrSpacesTestWithSmallHeapOldLargeObjectSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestWithSmallHeapOldLargeObjectSpaceTest>>(TestFactoryImplVtable::<SpacesTestWithSmallHeapOldLargeObjectSpaceTest>::new_spaces_test_with_small_heap_old_large_object_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTest::construct(this as *mut WithHeapInternalsTest);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithHeapInternalsTest::destroy(this as *mut WithHeapInternalsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldLargeObjectSpaceTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest),
    pub delete: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest),
    pub set_up: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest),
    pub tear_down: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest),
    pub test_body: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest),
    pub setup: unsafe fn(*mut SpacesTestWithSmallHeapOldLargeObjectSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestWithSmallHeapOldLargeObjectSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestWithSmallHeapOldLargeObjectSpaceTestVtable {
        destroy: SpacesTestWithSmallHeapOldLargeObjectSpaceTest::destroy,
        delete: |p0| unsafe {
            SpacesTestWithSmallHeapOldLargeObjectSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestWithSmallHeapOldLargeObjectSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The test verifies that committed size of a space is less then some threshold.
/// Debug builds pull in all sorts of additional instrumentation that increases
/// heap sizes. E.g. CSA_DCHECK creates on-heap strings for error messages. These
/// messages are also not stable if files are moved and modified during the build
/// process (jumbo builds).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestSizeOfInitialHeapTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestSizeOfInitialHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        // Bootstrapping without a snapshot causes more allocations.
        if !Isolate::snapshot_available(isolate) {
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Skip this test on the custom snapshot builder.
        if !Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(
            &mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::new_string(
                        this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        c"assertEquals".as_ptr(),
                    ),
                ),
            ),
        ))) {
            return;
        }
        // Initial size of LO_SPACE
        let object = Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace;
        let initial_lo_space: usize = LargeObjectSpace::size(object);
        let max_initial_size_per_space = (2 * MB) as usize;
        // Freshly initialized VM gets by with the snapshot size (which is below
        // kMaxInitialSizePerSpace per space).
        let heap = Isolate::heap(isolate);
        let mut i = AllocationSpace::FIRST_GROWABLE_PAGED_SPACE as i32;
        while i <= AllocationSpace::LAST_GROWABLE_PAGED_SPACE as i32 {
            'next: {
                if Heap::paged_space(heap, i).is_null() {
                    break 'next;
                }
                // Debug code can be very large, so skip CODE_SPACE if we are generating it.
                if i == AllocationSpace::CODE_SPACE as i32 && FlagValues::DEBUG_CODE.to_bool() {
                    break 'next;
                }
                // Check that the initial heap is also below the limit.
                let object_2 = Heap::paged_space(heap, i) as *const BaseSpace;
                let _cmp = cmp_le_impl_usize(BaseSpace::committed_memory(object_2), max_initial_size_per_space);
                rt::check!(_cmp, v8_fatal, c"heap->paged_space(i)->CommittedMemory() <= kMaxInitialSizePerSpace");
            }
            i += 1;
        }
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::run_js_object(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>, c"/*empty*/".as_ptr());
        // No large objects required to perform the above steps.
        let object_2 = Heap::lo_space(Isolate::heap(isolate)) as *const LargeObjectSpace;
        let _cmp = cmp_eq_impl_usize_2(initial_lo_space, LargeObjectSpace::size(object_2));
        rt::check!(_cmp, v8_fatal, c"initial_lo_space == static_cast<size_t>(isolate->heap()->lo_space()->Size())");
    }
}

pub static SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_size_of_initial_heap_test_test_info() {
    *SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestSizeOfInitialHeapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"SizeOfInitialHeap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 942);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 942), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 942), UniquePtrSpacesTestSizeOfInitialHeapTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestSizeOfInitialHeapTest>>(TestFactoryImplVtable::<SpacesTestSizeOfInitialHeapTest>::new_spaces_test_size_of_initial_heap_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestSizeOfInitialHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The test verifies that committed size of a space is less then some threshold.
        // Debug builds pull in all sorts of additional instrumentation that increases
        // heap sizes. E.g. CSA_DCHECK creates on-heap strings for error messages. These
        // messages are also not stable if files are moved and modified during the build
        // process (jumbo builds).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestSizeOfInitialHeapTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest),
    pub delete: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest),
    pub set_up: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest),
    pub tear_down: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest),
    pub test_body: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest),
    pub setup: unsafe fn(*mut SpacesTestSizeOfInitialHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestSizeOfInitialHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestSizeOfInitialHeapTestVtable {
        destroy: SpacesTestSizeOfInitialHeapTest::destroy,
        delete: |p0| unsafe {
            SpacesTestSizeOfInitialHeapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestSizeOfInitialHeapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress777177Test {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestRegress777177Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(save_flags = SaveFlags::construct());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        let heap =
            Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ));
        let old_space = Heap::old_space(heap);
        let old_space_allocator = HeapAllocator::old_space_allocator(Heap::allocator(heap));
        let mut observer = Observer::new(128);
        MainAllocator::free_linear_allocation_area(old_space_allocator);
        MainAllocator::add_allocation_observer(old_space_allocator, &raw mut observer as *mut AllocationObserver);
        let area_size = PagedSpaceBase::area_size(old_space as *const PagedSpaceBase);
        let max_object_size = MAX_REGULAR_HEAP_OBJECT_SIZE;
        let filler_size = area_size.wrapping_sub(max_object_size);
        {
            // Ensure a new linear allocation area on a fresh page.
            let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(old_space as *mut PagedSpace);
            let result = MainAllocator::allocate_raw(
                old_space_allocator,
                StrongAlias::<HeapObjectSizeTag, u32>::from_move(filler_size as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            let obj = result.to_object_checked();
            Heap::create_filler_object_at(
                heap,
                obj.address(),
                filler_size,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                optional::<AllocationType>::new_allocation_type(),
            );
        }
        // Allocate all bytes of the linear allocation area. This moves top and
        // top_on_previous_step to the next page.
        let result = MainAllocator::allocate_raw(
            old_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(max_object_size as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        // Simulate allocation folding moving the top pointer back.
        MainAllocator::reset_lab(
            old_space_allocator,
            obj.address(),
            MainAllocator::limit(HeapAllocator::old_space_allocator(Heap::allocator(heap))),
            MainAllocator::limit(HeapAllocator::old_space_allocator(Heap::allocator(heap))),
        );
        // This triggers assert in crbug.com/777177.
        let result = MainAllocator::allocate_raw(
            old_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(filler_size as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        Heap::create_filler_object_at(
            heap,
            obj.address(),
            filler_size,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        MainAllocator::remove_allocation_observer(old_space_allocator, &raw mut observer as *mut AllocationObserver);
    }
}

pub static SPACES_TEST_REGRESS777177_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_regress777177_test_test_info() {
    *SPACES_TEST_REGRESS777177_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestRegress777177Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress777177".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 991);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 991), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 991), UniquePtrSpacesTestRegress777177Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestRegress777177Test>>(TestFactoryImplVtable::<SpacesTestRegress777177Test>::new_spaces_test_regress777177_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestRegress777177Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_REGRESS777177_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress777177TestVtable {
    pub destroy: unsafe fn(*mut SpacesTestRegress777177Test),
    pub delete: unsafe fn(*mut SpacesTestRegress777177Test),
    pub set_up: unsafe fn(*mut SpacesTestRegress777177Test),
    pub tear_down: unsafe fn(*mut SpacesTestRegress777177Test),
    pub test_body: unsafe fn(*mut SpacesTestRegress777177Test),
    pub setup: unsafe fn(*mut SpacesTestRegress777177Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_REGRESS777177_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestRegress777177TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestRegress777177TestVtable {
            destroy: SpacesTestRegress777177Test::destroy,
            delete: |p0| unsafe {
                SpacesTestRegress777177Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestRegress777177Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress791582Test {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestRegress791582Test {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        let new_space_allocator = HeapAllocator::new_space_allocator(Heap::allocator(heap));
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::grow_new_space_to_maximum_capacity(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let until_page_end = Heap::new_space_limit(heap).wrapping_sub(Heap::new_space_top(heap)) as i32;
        if !is_aligned_i32_i32(until_page_end, TAGGED_SIZE) {
            // The test works if the size of allocation area size is a multiple of
            // pointer size. This is usually the case unless some allocation observer
            // is already active (e.g. incremental marking observer).
            return;
        }
        let mut observer = Observer::new(128);
        MainAllocator::free_linear_allocation_area(new_space_allocator);
        MainAllocator::add_allocation_observer(new_space_allocator, &raw mut observer as *mut AllocationObserver);
        let result = MainAllocator::allocate_raw(
            new_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(until_page_end as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        Heap::create_filler_object_at(
            heap,
            obj.address(),
            until_page_end,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        // Simulate allocation folding moving the top pointer back.
        let new_space = IsolateData::new_allocation_info(Isolate::isolate_data_mut(isolate));
        *LinearAllocationArea::top_address(new_space) = obj.address();
        // This triggers assert in crbug.com/791582
        let result = MainAllocator::allocate_raw(
            new_space_allocator,
            StrongAlias::<HeapObjectSizeTag, u32>::from_move(256),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        Heap::create_filler_object_at(
            heap,
            obj.address(),
            256,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        MainAllocator::remove_allocation_observer(new_space_allocator, &raw mut observer as *mut AllocationObserver);
    }
}

pub static SPACES_TEST_REGRESS791582_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_regress791582_test_test_info() {
    *SPACES_TEST_REGRESS791582_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestRegress791582Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"Regress791582".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1041);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1041), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1041), UniquePtrSpacesTestRegress791582Test::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestRegress791582Test>>(TestFactoryImplVtable::<SpacesTestRegress791582Test>::new_spaces_test_regress791582_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestRegress791582Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_REGRESS791582_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress791582TestVtable {
    pub destroy: unsafe fn(*mut SpacesTestRegress791582Test),
    pub delete: unsafe fn(*mut SpacesTestRegress791582Test),
    pub set_up: unsafe fn(*mut SpacesTestRegress791582Test),
    pub tear_down: unsafe fn(*mut SpacesTestRegress791582Test),
    pub test_body: unsafe fn(*mut SpacesTestRegress791582Test),
    pub setup: unsafe fn(*mut SpacesTestRegress791582Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_REGRESS791582_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestRegress791582TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SpacesTestRegress791582TestVtable {
            destroy: SpacesTestRegress791582Test::destroy,
            delete: |p0| unsafe {
                SpacesTestRegress791582Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SpacesTestRegress791582Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestNoMemoryForNewPageTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestNoMemoryForNewPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        let heap = Isolate::heap(isolate);
        // Memory allocator that will fail to allocate any pages.
        let mut failing_allocator = FailingPageAllocator::new();
        rt::object!(
            test_allocator_scope =
                TestMemoryAllocatorScope::construct(isolate, 0, &raw mut failing_allocator as *mut PageAllocator)
        );
        let memory_allocator = TestMemoryAllocatorScope::allocator(test_allocator_scope);
        rt::object!(faked_space = OldSpace::construct(heap));
        let page = MemoryAllocator::allocate_page(
            memory_allocator,
            AllocationMode::Regular,
            faked_space as *mut Space,
            Executability::NOT_EXECUTABLE,
        );
        check_null!(page, c"(page) == nullptr");
    }
}

pub static SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_no_memory_for_new_page_test_test_info() {
    *SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestNoMemoryForNewPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"NoMemoryForNewPage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1086);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1086), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1086), UniquePtrSpacesTestNoMemoryForNewPageTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestNoMemoryForNewPageTest>>(TestFactoryImplVtable::<SpacesTestNoMemoryForNewPageTest>::new_spaces_test_no_memory_for_new_page_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestNoMemoryForNewPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestNoMemoryForNewPageTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest),
    pub delete: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest),
    pub set_up: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest),
    pub tear_down: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest),
    pub test_body: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest),
    pub setup: unsafe fn(*mut SpacesTestNoMemoryForNewPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestNoMemoryForNewPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestNoMemoryForNewPageTestVtable {
        destroy: SpacesTestNoMemoryForNewPageTest::destroy,
        delete: |p0| unsafe {
            SpacesTestNoMemoryForNewPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestNoMemoryForNewPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsOnePageTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestReadOnlySpaceMetricsOnePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::size(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Size() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::capacity(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Capacity() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(BaseSpace::committed_memory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::committed_physical_memory(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        ReadOnlySpace::allocate_raw(faked_space, 16, AllocationAlignment::TaggedAligned);
        ReadOnlySpace::shrink_pages(faked_space);
        ReadOnlySpace::seal(faked_space, SealMode::DoNotDetachFromHeap);
        // Allocated objects size.
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::size(faked_space), 16);
        rt::check!(_cmp, v8_fatal, c"faked_space->Size() == 16");
        let committed_memory = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(ReadOnlySpace::size(faked_space)),
            MemoryAllocator::get_commit_page_size(),
        );
        // Amount of OS allocated memory.
        check_eq_3!(
            BaseSpace::committed_memory(faked_space as *const BaseSpace),
            committed_memory,
            c"faked_space->CommittedMemory() == committed_memory"
        );
        check_eq_3!(
            ReadOnlySpace::committed_physical_memory(faked_space),
            committed_memory,
            c"faked_space->CommittedPhysicalMemory() == committed_memory"
        );
        // Capacity will be one OS page minus the page header.
        check_eq_3!(
            ReadOnlySpace::capacity(faked_space),
            committed_memory.wrapping_sub(MemoryChunkLayout::object_start_offset_in_data_page()),
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_one_page_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestReadOnlySpaceMetricsOnePageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReadOnlySpaceMetrics_OnePage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1101);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1101), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1101), UniquePtrSpacesTestReadOnlySpaceMetricsOnePageTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestReadOnlySpaceMetricsOnePageTest>>(TestFactoryImplVtable::<SpacesTestReadOnlySpaceMetricsOnePageTest>::new_spaces_test_read_only_space_metrics_one_page_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestReadOnlySpaceMetricsOnePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsOnePageTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest),
    pub delete: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest),
    pub set_up: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest),
    pub tear_down: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest),
    pub test_body: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest),
    pub setup: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsOnePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestReadOnlySpaceMetricsOnePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsOnePageTestVtable {
        destroy: SpacesTestReadOnlySpaceMetricsOnePageTest::destroy,
        delete: |p0| unsafe {
            SpacesTestReadOnlySpaceMetricsOnePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestReadOnlySpaceMetricsOnePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::size(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Size() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::capacity(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Capacity() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(BaseSpace::committed_memory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::committed_physical_memory(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object just under an OS page in size.
        let object_size = (MemoryAllocator::get_commit_page_size() as i32).wrapping_sub(API_TAGGED_SIZE);
        let expected_alignment = DOUBLE_SIZE;
        let mut object = ReadOnlySpace::allocate_raw(faked_space, object_size, AllocationAlignment::DoubleAligned)
            .to_object_checked();
        let _cmp = cmp_eq_impl_13::<usize, i32>(object.address() % expected_alignment as usize, 0);
        rt::check!(_cmp, v8_fatal, c"object.address() % kExpectedAlignment == 0");
        object = ReadOnlySpace::allocate_raw(faked_space, object_size, AllocationAlignment::DoubleAligned)
            .to_object_checked();
        let _cmp = cmp_eq_impl_13::<usize, i32>(object.address() % expected_alignment as usize, 0);
        rt::check!(_cmp, v8_fatal, c"object.address() % kExpectedAlignment == 0");
        // Calculate size of allocations based on area_start.
        let area_start =
            ReadOnlyPage::get_area_start(*VectorReadOnlyPage::back_const(ReadOnlySpace::pages(faked_space)));
        let mut top = round_up_usize(area_start, expected_alignment as isize).wrapping_add(object_size as usize);
        top = round_up_usize(top, expected_alignment as isize).wrapping_add(object_size as usize);
        let expected_size = top.wrapping_sub(area_start);
        ReadOnlySpace::shrink_pages(faked_space);
        ReadOnlySpace::seal(faked_space, SealMode::DoNotDetachFromHeap);
        // Allocated objects size may will contain 4 bytes of padding on 32-bit or
        // with pointer compression.
        check_eq_3!(ReadOnlySpace::size(faked_space), expected_size, c"faked_space->Size() == expected_size");
        let committed_memory = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(ReadOnlySpace::size(faked_space)),
            MemoryAllocator::get_commit_page_size(),
        );
        check_eq_3!(
            BaseSpace::committed_memory(faked_space as *const BaseSpace),
            committed_memory,
            c"faked_space->CommittedMemory() == committed_memory"
        );
        check_eq_3!(
            ReadOnlySpace::committed_physical_memory(faked_space),
            committed_memory,
            c"faked_space->CommittedPhysicalMemory() == committed_memory"
        );
        // Capacity will be 3 OS pages minus the page header.
        check_eq_3!(
            ReadOnlySpace::capacity(faked_space),
            committed_memory.wrapping_sub(MemoryChunkLayout::object_start_offset_in_data_page()),
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_aligned_allocations_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestReadOnlySpaceMetricsAlignedAllocationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReadOnlySpaceMetrics_AlignedAllocations".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1135);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1135), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1135), UniquePtrSpacesTestReadOnlySpaceMetricsAlignedAllocationsTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest>>(TestFactoryImplVtable::<SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest>::new_spaces_test_read_only_space_metrics_aligned_allocations_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsAlignedAllocationsTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest),
    pub delete: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest),
    pub set_up: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest),
    pub tear_down: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest),
    pub test_body: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest),
    pub setup:
        unsafe fn(*mut SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestReadOnlySpaceMetricsAlignedAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsAlignedAllocationsTestVtable {
        destroy: SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest::destroy,
        delete: |p0| unsafe {
            SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)));
        let faked_space = ReadOnlySpaceScope::space(scope);
        // Initially no memory.
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::size(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Size() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::capacity(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->Capacity() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(BaseSpace::committed_memory(faked_space as *const BaseSpace), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedMemory() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::committed_physical_memory(faked_space), 0);
        rt::check!(_cmp, v8_fatal, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object that's too big to have more than one on a page.

        let object_size = round_up_x_i32(
            (MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE) / 2 + 16) as i32,
            TAGGED_SIZE as isize,
        );
        let _cmp = cmp_gt_impl_i32_usize(
            object_size.wrapping_mul(2),
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE),
        );
        rt::check!(_cmp, v8_fatal, c"object_size * 2 > MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE)");
        ReadOnlySpace::allocate_raw(faked_space, object_size, AllocationAlignment::TaggedAligned);
        // Then allocate another so it expands the space to two pages.
        ReadOnlySpace::allocate_raw(faked_space, object_size, AllocationAlignment::TaggedAligned);
        ReadOnlySpace::shrink_pages(faked_space);
        ReadOnlySpace::seal(faked_space, SealMode::DoNotDetachFromHeap);
        // Allocated objects size.
        let _cmp = cmp_eq_impl_13::<usize, i32>(ReadOnlySpace::size(faked_space), object_size.wrapping_mul(2));
        rt::check!(_cmp, v8_fatal, c"faked_space->Size() == object_size * 2");
        // Amount of OS allocated memory.
        let committed_memory_per_page = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(object_size as usize),
            MemoryAllocator::get_commit_page_size(),
        );
        check_eq_3!(
            BaseSpace::committed_memory(faked_space as *const BaseSpace),
            2usize.wrapping_mul(committed_memory_per_page),
            c"faked_space->CommittedMemory() == 2 * committed_memory_per_page"
        );
        check_eq_3!(
            ReadOnlySpace::committed_physical_memory(faked_space),
            2usize.wrapping_mul(committed_memory_per_page),
            c"faked_space->CommittedPhysicalMemory() == 2 * committed_memory_per_page"
        );
        // Capacity will be the space up to the amount of committed memory minus the
        // page headers.
        let capacity_per_page = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(object_size as usize),
            MemoryAllocator::get_commit_page_size(),
        )
        .wrapping_sub(MemoryChunkLayout::object_start_offset_in_data_page());
        check_eq_3!(
            ReadOnlySpace::capacity(faked_space),
            2usize.wrapping_mul(capacity_per_page),
            c"faked_space->Capacity() == 2 * capacity_per_page"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_two_pages_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestReadOnlySpaceMetricsTwoPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReadOnlySpaceMetrics_TwoPages".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1186);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1186), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1186), UniquePtrSpacesTestReadOnlySpaceMetricsTwoPagesTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestReadOnlySpaceMetricsTwoPagesTest>>(TestFactoryImplVtable::<SpacesTestReadOnlySpaceMetricsTwoPagesTest>::new_spaces_test_read_only_space_metrics_two_pages_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsTwoPagesTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest),
    pub delete: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest),
    pub set_up: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest),
    pub tear_down: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest),
    pub test_body: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest),
    pub setup: unsafe fn(*mut SpacesTestReadOnlySpaceMetricsTwoPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestReadOnlySpaceMetricsTwoPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsTwoPagesTestVtable {
        destroy: SpacesTestReadOnlySpaceMetricsTwoPagesTest::destroy,
        delete: |p0| unsafe {
            SpacesTestReadOnlySpaceMetricsTwoPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestReadOnlySpaceMetricsTwoPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    pub base: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
}

impl SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    pub unsafe fn test_body(this: *mut Self) {
        // --stress-concurrent-allocation is re-checked by the heap's allocation
        // observer on every step, so disabling it on the already created isolate is
        // sufficient for simulate_full_space.
        rt::object!(
            scope_stress_concurrent_allocation =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false)
        );
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)) as *mut PagedSpace);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        // The pooled chunk count is IsolateGroup-wide, so this relies on the fixture
        // isolate being the only isolate in the group.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), c"heap()->memory_allocator()->GetPooledChunksCount()".as_ptr(), &0, &MemoryAllocator::get_pooled_chunks_count(Heap::memory_allocator(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin))));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(),
                        1623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_eager_discarding_in_collect_all_available_garbage_test_test_info() {
    *SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSpacesTestEagerDiscardingInCollectAllAvailableGarbageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SpacesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"EagerDiscardingInCollectAllAvailableGarbage".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1614);
            t_2.live()
        }, get_type_id_test_with_heap_internals(), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1614), SuiteApiResolver::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".as_ptr(), 1614), UniquePtrSpacesTestEagerDiscardingInCollectAllAvailableGarbageTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest>>(TestFactoryImplVtable::<SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest>::new_spaces_test_eager_discarding_in_collect_all_available_garbage_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestEagerDiscardingInCollectAllAvailableGarbageTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest),
    pub delete: unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest),
    pub set_up: unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest),
    pub tear_down: unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest),
    pub test_body: unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest),
    pub setup:
        unsafe fn(*mut SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SpacesTestEagerDiscardingInCollectAllAvailableGarbageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SpacesTestEagerDiscardingInCollectAllAvailableGarbageTestVtable {
        destroy: SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest::destroy,
        delete: |p0| unsafe {
            SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
