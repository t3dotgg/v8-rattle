// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/spaces-unittest.cc

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_internal::{API_TAGGED_SIZE, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorSharedMemory,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrSpacesTestAllocationObserverTest, UniquePtrSpacesTestCodeRangeAddressReuseTest,
    UniquePtrSpacesTestCompactionSpaceMergeTest, UniquePtrSpacesTestComputeDiscardMemoryAreasTest,
    UniquePtrSpacesTestEagerDiscardingInCollectAllAvailableGarbageTest,
    UniquePtrSpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest,
    UniquePtrSpacesTestFreeListSelectFreeListCategoryTypeTest, UniquePtrSpacesTestInlineAllocationObserverCadenceTest,
    UniquePtrSpacesTestMemoryAllocatorTest, UniquePtrSpacesTestMutablePageTest,
    UniquePtrSpacesTestNoMemoryForNewPageTest, UniquePtrSpacesTestPagedNewSpaceTest,
    UniquePtrSpacesTestPreparedPagesTest, UniquePtrSpacesTestReadOnlySpaceMetricsAlignedAllocationsTest,
    UniquePtrSpacesTestReadOnlySpaceMetricsOnePageTest, UniquePtrSpacesTestReadOnlySpaceMetricsTwoPagesTest,
    UniquePtrSpacesTestRegress777177Test, UniquePtrSpacesTestRegress791582Test,
    UniquePtrSpacesTestSemiSpaceNewSpaceTest, UniquePtrSpacesTestSizeOfInitialHeapTest,
    UniquePtrSpacesTestTrustedSpaceNullPageTest, UniquePtrSpacesTestWithSmallHeapOldLargeObjectSpaceTest,
    UniquePtrSpacesTestWithSmallHeapOldSpaceTest, UniquePtrSpacesTestWriteBarriersTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{
    check, check_4, check_eq, check_eq_3, check_ge, check_gt, check_le, check_lt, check_lt_2, check_not_null,
    check_null, cmp_gt_impl, v8_fatal,
};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, SafeHeapObjectSize};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, CompactionSpaceKind, DOUBLE_SIZE, Executability,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::copies::base::macros::{is_aligned_i32_i32, round_up_value_i32, round_up_value_u32};
use crate::src::copies::lib::memory::{
    make_unique_old_large_object_space, make_unique_old_space, make_unique_paged_new_space,
    make_unique_semi_space_new_space,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::allocation_observer::{AllocationObserver, PauseAllocationObserversScope};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::code_range::CodeRangeAddressHint;
use crate::src::heap::free_list::{CATEGORIES_MIN, FIRST_CATEGORY, FreeList, LAST_CATEGORY_STATIC, SmallBlocksMode};
use crate::src::heap::heap::{AlwaysAllocateScopeForTesting, Heap, HeapState};
use crate::src::heap::large_spaces::{LargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_allocator::{AllocationMode, MemoryAllocator, MemoryAllocatorFreeMode};
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{CompactionSpace, DestinationHeap, OldSpace, PagedSpace};
use crate::src::heap::read_only_spaces::{ReadOnlySpace, SealMode};
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::src::heap::spaces::SpaceWithLinearArea;
use crate::src::heap::sweeper::Sweeper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::allocation::get_platform_page_allocator;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::{make_unique_compaction_space, make_unique_memory_allocator};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_u32_usize, cmp_helper_le_u32_usize, cmp_helper_lt_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals, get_type_id_with_small_heap_flags_mixin,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap, WithHeapInternals};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithPlatform, WithInternalIsolateMixin, WithInternalIsolateMixinWithCppHeap, WithIsolateMixin,
    WithIsolateScopeMixin, WithIsolateScopeMixinTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_lt_4, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

// The two scopes below must live in v8::internal::heap because Heap and
// MemoryAllocator befriend them under that name (see heap.h and
// memory-allocator.h).

/// Temporarily sets a given allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMemoryAllocatorScope {
    pub isolate: Ptr<Isolate>,
    pub old_allocator: unique_ptr<MemoryAllocator, default_delete<MemoryAllocator>>,
    pub code_pages: vector<MemoryRange, allocator<MemoryRange>>,
}

impl TestMemoryAllocatorScope {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, max_capacity: usize, page_allocator: Ptr<PageAllocator>) {
        self.m().isolate = isolate;
        self.m().old_allocator = unique_ptr::new_move(isolate.heap_mut().memory_allocator.p());
        self.m().code_pages = vector::<MemoryRange, allocator<MemoryRange>>::new();
        // Save the code pages for restoring them later on because the constructor
        // of MemoryAllocator will change them.
        isolate.get_code_pages().swap(self.code_pages.p());
        let effective_allocator: Ptr<PageAllocator> =
            if !page_allocator.is_null() { page_allocator } else { isolate.page_allocator() };
        {
            rt::scoped!(unique_ptr<MemoryAllocator, default_delete<MemoryAllocator>>, t = make_unique_memory_allocator(isolate, effective_allocator, effective_allocator, isolate.isolate_group().memory_pool(), max_capacity));
            isolate.heap_mut().memory_allocator.assign_move::<(), (), ()>(t.p());
        }
        if !page_allocator.is_null() {
            isolate.heap_mut().memory_allocator.m().data_page_allocator = page_allocator;
        }
    }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<MemoryAllocator> { self.isolate.heap_mut().memory_allocator_mut() }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.heap_mut().memory_allocator_mut().release_pooled_chunks_immediately();
        self.isolate.heap_mut().memory_allocator_mut().tear_down();
        self.isolate.heap_mut().memory_allocator.swap(self.old_allocator.p());
        self.isolate.get_code_pages().swap(self.code_pages.p());
        self.code_pages.destroy();
        self.old_allocator.destroy::<(), (), (), ()>();
    }
}

impl rt::Destroy for TestMemoryAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMemoryAllocatorScope) { TestMemoryAllocatorScope::destroy(&*this) }
}

/// Temporarily sets a given code page allocator in an isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCodePageAllocatorScope {
    pub isolate: Ptr<Isolate>,
    pub old_code_page_allocator: Ptr<PageAllocator>,
}

impl TestCodePageAllocatorScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, code_page_allocator: Ptr<PageAllocator>) -> Self {
        let this =
            Self { isolate, old_code_page_allocator: isolate.heap_mut().memory_allocator_mut().code_page_allocator() };
        isolate.heap_mut().memory_allocator_mut().m().code_page_allocator = code_page_allocator;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.heap_mut().memory_allocator_mut().m().code_page_allocator = self.old_code_page_allocator;
    }
}

impl rt::Destroy for TestCodePageAllocatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCodePageAllocatorScope) { TestCodePageAllocatorScope::destroy(&*this) }
}

pub unsafe fn allocate_unaligned(
    allocator: Ptr<MainAllocator>,
    space: Ptr<SpaceWithLinearArea>,
    size: i32,
) -> TaggedHeapObject {
    let allocation = allocator.allocate_raw(
        SafeHeapObjectSize::new(size as u32),
        AllocationAlignment::TaggedAligned,
        AllocationOrigin::Runtime,
        AllocationHint::new(),
    );
    check!(!allocation.is_failure(), c"!allocation.IsFailure()");
    let mut filler = TaggedHeapObject::new();
    check!(allocation.to::<HeapObject, _>(filler.p()), c"allocation.To(&filler)");
    space.heap().create_filler_object_at(filler.address(), size, ClearFreedMemoryMode::new(false), optional_2::new());
    filler
}

pub unsafe fn allocate_unaligned_old_large_object_space(
    allocator: Ptr<OldLargeObjectSpace>,
    space: Ptr<OldLargeObjectSpace>,
    size: i32,
) -> TaggedHeapObject {
    let allocation = allocator.allocate_raw(space.heap().main_thread_local_heap(), size, AllocationHint::new());
    check!(!allocation.is_failure(), c"!allocation.IsFailure()");
    let mut filler = TaggedHeapObject::new();
    check!(allocation.to::<HeapObject, _>(filler.p()), c"allocation.To(&filler)");
    space.heap().create_filler_object_at(filler.address(), size, ClearFreedMemoryMode::new(false), optional_2::new());
    filler
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Observer {
    pub base: AllocationObserver,
    pub count: i32,
}

rt::derives!(Observer, base: AllocationObserver);

impl Observer {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }

    #[inline]
    pub unsafe fn new(step_size: isize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size), count: 0 };
        this.vptr = Ptr::new(rt::table!(OBSERVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn step(&self, bytes_allocated: i32, addr: usize, p3: usize) {
        self.m().count = self.count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn count(&self) -> i32 { self.count }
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
    type_info: ptr::null(),
    slots: ObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
        get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
    },
},));

pub unsafe fn test_allocation_observer<T: Copy>(i_isolate: Ptr<Isolate>, space: Ptr<T>, allocator: Ptr<MainAllocator>) {
    let mut observer1 = Observer::new(128);
    i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    allocator.add_allocation_observer(observer1.p().cast());
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    allocate_unaligned(allocator, space.cast(), 64);
    check_eq!(observer1.count(), 0, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    allocate_unaligned(allocator, space.cast(), 64);
    check_eq!(observer1.count(), 1, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    allocate_unaligned(allocator, space.cast(), 136);
    check_eq!(observer1.count(), 2, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    allocate_unaligned(allocator, space.cast(), 1024);
    check_eq!(observer1.count(), 3, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        allocate_unaligned(allocator, space.cast(), 32);
    }
    check_eq!(observer1.count(), 19, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    allocator.add_allocation_observer(observer2.p().cast());
    allocate_unaligned(allocator, space.cast(), 2048);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 1, c"observer2.count() == 1");
    allocate_unaligned(allocator, space.cast(), 104);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 2, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    allocator.remove_allocation_observer(observer1.p().cast());
    allocate_unaligned(allocator, space.cast(), 384);
    // no more notifications.
    let _cmp = observer1.count() == 20;
    rt::check!(_cmp, v8_fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = observer2.count() == 3;
    rt::check!(_cmp, v8_fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    allocate_unaligned(allocator, space.cast(), 48);
    check_eq!(observer2.count(), 3, c"observer2.count() == 3");
    {
        i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(i_isolate.heap_mut()));
        check_eq!(observer2.count(), 3, c"observer2.count() == 3");
        allocate_unaligned(allocator, space.cast(), 384);
        check_eq!(observer2.count(), 3, c"observer2.count() == 3");
        i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    }
    check_eq!(observer2.count(), 3, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    allocate_unaligned(allocator, space.cast(), 48);
    check_eq!(observer2.count(), 4, c"observer2.count() == 4");
    allocator.remove_allocation_observer(observer2.p().cast());
    allocate_unaligned(allocator, space.cast(), 384);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 4, c"observer2.count() == 4");
}

pub unsafe fn test_allocation_observer_old_large_object_space(
    i_isolate: Ptr<Isolate>,
    space: Ptr<OldLargeObjectSpace>,
    allocator: Ptr<OldLargeObjectSpace>,
) {
    let mut observer1 = Observer::new(128);
    i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    allocator.add_allocation_observer(observer1.p().cast());
    // The observer should not get notified if we have only allocated less than
    // 128 bytes.
    allocate_unaligned_old_large_object_space(allocator, space, 64);
    check_eq!(observer1.count(), 0, c"observer1.count() == 0");
    // The observer should get called when we have allocated exactly 128 bytes.
    allocate_unaligned_old_large_object_space(allocator, space, 64);
    check_eq!(observer1.count(), 1, c"observer1.count() == 1");
    // Another >128 bytes should get another notification.
    allocate_unaligned_old_large_object_space(allocator, space, 136);
    check_eq!(observer1.count(), 2, c"observer1.count() == 2");
    // Allocating a large object should get only one notification.
    allocate_unaligned_old_large_object_space(allocator, space, 1024);
    check_eq!(observer1.count(), 3, c"observer1.count() == 3");
    // Allocating another 2048 bytes in small objects should get 16
    // notifications.
    for _ in 0..64i32 {
        allocate_unaligned_old_large_object_space(allocator, space, 32);
    }
    check_eq!(observer1.count(), 19, c"observer1.count() == 19");
    // Multiple observers should work.
    let mut observer2 = Observer::new(96);
    i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    allocator.add_allocation_observer(observer2.p().cast());
    allocate_unaligned_old_large_object_space(allocator, space, 2048);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 1, c"observer2.count() == 1");
    allocate_unaligned_old_large_object_space(allocator, space, 104);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 2, c"observer2.count() == 2");
    // Callback should stop getting called after an observer is removed.
    allocator.remove_allocation_observer(observer1.p().cast());
    allocate_unaligned_old_large_object_space(allocator, space, 384);
    // no more notifications.
    let _cmp = observer1.count() == 20;
    rt::check!(_cmp, v8_fatal, c"observer1.count() == 20");
    // this one is still active.
    let _cmp = observer2.count() == 3;
    rt::check!(_cmp, v8_fatal, c"observer2.count() == 3");
    // Ensure that PauseInlineAllocationObserversScope work correctly.
    allocate_unaligned_old_large_object_space(allocator, space, 48);
    check_eq!(observer2.count(), 3, c"observer2.count() == 3");
    {
        i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(i_isolate.heap_mut()));
        check_eq!(observer2.count(), 3, c"observer2.count() == 3");
        allocate_unaligned_old_large_object_space(allocator, space, 384);
        check_eq!(observer2.count(), 3, c"observer2.count() == 3");
        i_isolate.heap_mut().free_main_thread_linear_allocation_areas();
    }
    check_eq!(observer2.count(), 3, c"observer2.count() == 3");
    // Coupled with the 48 bytes allocated before the pause, another 48 bytes
    // allocated here should trigger a notification.
    allocate_unaligned_old_large_object_space(allocator, space, 48);
    check_eq!(observer2.count(), 4, c"observer2.count() == 4");
    allocator.remove_allocation_observer(observer2.p().cast());
    allocate_unaligned_old_large_object_space(allocator, space, 384);
    check_eq!(observer1.count(), 20, c"observer1.count() == 20");
    check_eq!(observer2.count(), 4, c"observer2.count() == 4");
}

pub unsafe fn verify_memory_chunk(
    isolate: Ptr<Isolate>,
    code_page_allocator: Ptr<PageAllocator>,
    area_size: usize,
    executable: Executability,
    space: Ptr<LargeObjectSpace>,
) {
    let heap = isolate.heap_mut();
    rt::object!(test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, heap.max_reserved(), Ptr::null()));
    let memory_allocator = test_allocator_scope.allocator();
    let _test_code_page_allocator_scope = rt::scoped(TestCodePageAllocatorScope::new(isolate, code_page_allocator));
    let page_allocator = memory_allocator.page_allocator(space.identity());
    let allocatable_memory_area_offset = MemoryChunkLayout::object_start_offset_in_memory_chunk(space.identity());
    let memory_chunk =
        memory_allocator.allocate_large_page(space, area_size, executable, AllocationHint::new()).cast::<MutablePage>();
    assert_ne!(
        Ptr::to(&mut Ptr::null()),
        memory_chunk.p(),
        MutablePage,
        c"memory_chunk",
        c"../../test/unittests/heap/spaces-unittest.cc",
        253
    );
    let reserved_size: usize = if matches!(executable, Executability::EXECUTABLE) {
        round_up_usize(
            allocatable_memory_area_offset
                .wrapping_add(round_up_usize(area_size, page_allocator.commit_page_size() as isize)),
            page_allocator.commit_page_size() as isize,
        )
    } else {
        round_up_usize(
            allocatable_memory_area_offset.wrapping_add(area_size),
            page_allocator.commit_page_size() as isize,
        )
    };
    check_eq!(memory_chunk.size(), reserved_size, c"memory_chunk->size() == reserved_size");
    check_lt!(
        memory_chunk.area_start(),
        memory_chunk.chunk_address().wrapping_add(memory_chunk.size()),
        c"memory_chunk->area_start() < memory_chunk->ChunkAddress() + memory_chunk->size()"
    );
    check_le!(
        memory_chunk.area_end(),
        memory_chunk.chunk_address().wrapping_add(memory_chunk.size()),
        c"memory_chunk->area_end() <= memory_chunk->ChunkAddress() + memory_chunk->size()"
    );
    check_eq!(memory_chunk.area_size(), area_size, c"static_cast<size_t>(memory_chunk->area_size()) == area_size");
    memory_allocator.free(MemoryAllocatorFreeMode::Immediately, memory_chunk);
}

pub unsafe fn pseudorandom_area_size() -> u32 {
    *PSEUDORANDOM_AREA_SIZE_LO.p().m() = 18273u32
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

rt::derives!(WithSmallHeapFlagsMixin, base: Test);

impl WithSmallHeapFlagsMixin {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.save_flags.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.save_flags.construct();
        V8_FLAGS.max_heap_size.set(20);
        // These tests use their own old/large object space, which confuses the
        // incremental marker.
        V8_FLAGS.incremental_marking.set(false);
        // These tests don't expect GCs caused by concurrent allocations in the
        // background thread.
        V8_FLAGS.stress_concurrent_allocation.set(false);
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
        type_info: ptr::null(),
        slots: WithSmallHeapFlagsMixinVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// PageAllocator that always fails.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailingPageAllocator {
    pub base: PageAllocator,
}

rt::derives!(FailingPageAllocator, base: PageAllocator);

impl FailingPageAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: PageAllocator::new() };
        this.vptr = Ptr::new(rt::table!(FAILING_PAGE_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { PageAllocator::destroy(self); }

    #[inline]
    pub unsafe fn allocate_page_size(&self) -> usize { 1024 }

    #[inline]
    pub unsafe fn commit_page_size(&self) -> usize { 1024 }

    #[inline]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) {}

    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> { Ptr::null() }

    #[inline]
    pub unsafe fn allocate_pages(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        Ptr::null()
    }

    #[inline]
    pub unsafe fn free_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn release_pages(&self, address: Ptr<rt::c_void>, length: usize, new_length: usize) -> bool { false }

    #[inline]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool { false }

    #[inline]
    pub unsafe fn seal_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool { false }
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
    pub allocate_shared_pages:
        unsafe fn(
            *mut FailingPageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut FailingPageAllocator) -> bool,
}

pub static FAILING_PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<FailingPageAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FailingPageAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate_page_size: |p0| unsafe { (*p0).allocate_page_size() },
            commit_page_size: |p0| unsafe { (*p0).commit_page_size() },
            set_random_mmap_seed: |p0, p1| unsafe { (*p0).set_random_mmap_seed(p1) },
            get_random_mmap_addr: |p0| unsafe { (*p0).get_random_mmap_addr().raw() },
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
            },
            allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut PageAllocator)
                    .allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), p4)
                    .raw()
            },
            resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut PageAllocator).resize_allocation_at(
                    Ptr::new(p1),
                    p2,
                    p3,
                    PageAllocatorPermission::from_raw(p4),
                )
            },
            free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(Ptr::new(p1), p2) },
            release_pages: |p0, p1, p2, p3| unsafe { (*p0).release_pages(Ptr::new(p1), p2, p3) },
            set_permissions: |p0, p1, p2, p3| unsafe {
                (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
            },
            discard_system_pages: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut PageAllocator).discard_system_pages(Ptr::new(p1), p2)
            },
            decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(Ptr::new(p1), p2) },
            seal_pages: |p0, p1, p2| unsafe { (*p0).seal_pages(Ptr::new(p1), p2) },
            reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut PageAllocator).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
            },
            allocate_shared_pages: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut PageAllocator).allocate_shared_pages(p1, Ptr::new(p2))
            },
            can_allocate_shared_pages: |p0| unsafe { Ptr::new(p0 as *mut PageAllocator).can_allocate_shared_pages() },
        },
    },));

/// ReadOnlySpace cannot be torn down by a destructor because the destructor
/// cannot take an argument. Since these tests create ReadOnlySpaces not attached
/// to the Heap directly, they need to be destroyed to ensure the
/// MemoryAllocator's stats are all 0 at exit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpaceScope {
    pub heap: Ptr<Heap>,
    pub ro_space: ReadOnlySpace,
}

impl ReadOnlySpaceScope {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.ro_space.construct(heap);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ro_space.tear_down(self.heap.memory_allocator_mut());
        self.ro_space.destroy();
    }

    #[inline]
    pub unsafe fn space(&self) -> Ptr<ReadOnlySpace> { self.ro_space.p() }
}

impl rt::Destroy for ReadOnlySpaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlySpaceScope) { ReadOnlySpaceScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCompactionSpaceMergeTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestCompactionSpaceMergeTest, base: TestWithHeapInternals);

impl SpacesTestCompactionSpaceMergeTest {
    pub unsafe fn test_body(&self) {
        let heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut();
        let old_space = heap.old_space();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            old_space.p(),
            OldSpace,
            c"old_space",
            c"../../test/unittests/heap/spaces-unittest.cc",
            354
        );
        heap.set_gc_state(HeapState::MARK_COMPACT);
        rt::scoped!(unique_ptr<CompactionSpace, default_delete<CompactionSpace>>, compaction_space = make_unique_compaction_space(heap, AllocationSpace::OLD_SPACE, Executability::NOT_EXECUTABLE, CompactionSpaceKind::CompactionSpaceForMarkCompact, DestinationHeap::SameHeap));
        rt::object!(allocator = MainAllocator::construct(heap, compaction_space.get().cast(), MainAllocator::IN_GC));
        let begin = old_space.begin_mut();
        let end = old_space.end_mut();
        while begin.ne(end) {
            let p = begin.deref();
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            old_space.free_list().evict_free_list_items(p);
            begin.inc_normal_page();
        }
        // Cannot loop until "Available()" since we initially have 0 bytes available
        // and would thus neither grow, nor be able to allocate an object.
        let num_objects: i32 = 10;
        let num_objects_per_page = compaction_space.area_size() / MAX_REGULAR_HEAP_OBJECT_SIZE;
        let expected_pages: i32 = rt::div(num_objects + num_objects_per_page - 1, num_objects_per_page);
        for _ in 0..num_objects {
            let object = allocator
                .allocate_raw(
                    SafeHeapObjectSize::new(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                    AllocationAlignment::TaggedAligned,
                    AllocationOrigin::GC,
                    AllocationHint::new(),
                )
                .to_object_checked();
            heap.create_filler_object_at(
                object.address(),
                MAX_REGULAR_HEAP_OBJECT_SIZE,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
        }
        let pages_in_old_space = old_space.count_total_pages();
        let pages_in_compaction_space = compaction_space.count_total_pages();
        expect_eq!(
            expected_pages.p(),
            pages_in_compaction_space.p(),
            i32,
            i32,
            c"kExpectedPages",
            c"pages_in_compaction_space",
            c"../../test/unittests/heap/spaces-unittest.cc",
            388
        );
        allocator.free_linear_allocation_area();
        old_space.merge_compaction_space(compaction_space.get());
        expect_eq!(
            Ptr::to(&mut pages_in_old_space.wrapping_add(pages_in_compaction_space)),
            Ptr::to(&mut old_space.count_total_pages()),
            i32,
            i32,
            c"pages_in_old_space + pages_in_compaction_space",
            c"old_space->CountTotalPages()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            392
        );
        compaction_space.reset::<(), (), (), ()>(Ptr::null());
        heap.set_gc_state(HeapState::NOT_IN_GC);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompactionSpaceMerge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    351,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                351,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                351,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestCompactionSpaceMergeTest>(
                    TestFactoryImpl::<SpacesTestCompactionSpaceMergeTest>::new_spaces_test_compaction_space_merge_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestCompactionSpaceMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_COMPACTION_SPACE_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestCompactionSpaceMergeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWriteBarriersTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestWriteBarriersTest, base: TestWithHeapInternals);

impl SpacesTestWriteBarriersTest {
    pub unsafe fn test_body(&self) {
        // Test allocates a real page in OLD_SPACE to check various flag combinaton.
        let heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut();
        let old_space = heap.old_space();
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            old_space.p(),
            OldSpace,
            c"old_space",
            c"../../test/unittests/heap/spaces-unittest.cc",
            403
        );
        let begin = old_space.begin_mut();
        let end = old_space.end_mut();
        while begin.ne(end) {
            let p = begin.deref();
            // Unlink free lists from the main space to avoid reusing the memory for
            // compaction spaces.
            old_space.free_list().evict_free_list_items(p);
            begin.inc_normal_page();
        }
        heap.set_gc_state(HeapState::MARK_COMPACT);
        {
            rt::scoped!(unique_ptr<CompactionSpace, default_delete<CompactionSpace>>, compaction_space = make_unique_compaction_space(heap, AllocationSpace::OLD_SPACE, Executability::NOT_EXECUTABLE, CompactionSpaceKind::CompactionSpaceForMarkCompact, DestinationHeap::SameHeap));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_unique_ptr(compaction_space),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/spaces-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"compaction_space".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            417,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::object!(
                allocator = MainAllocator::construct(heap, compaction_space.get().cast(), MainAllocator::IN_GC)
            );
            let object = allocator
                .allocate_raw(
                    SafeHeapObjectSize::new(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                    AllocationAlignment::TaggedAligned,
                    AllocationOrigin::GC,
                    AllocationHint::new(),
                )
                .to_object_checked();
            heap.create_filler_object_at(
                object.address(),
                MAX_REGULAR_HEAP_OBJECT_SIZE,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut compaction_space.count_total_pages()),
                i32,
                i32,
                c"1",
                c"compaction_space->CountTotalPages()",
                c"../../test/unittests/heap/spaces-unittest.cc",
                427
            );
            let chunk = MemoryChunk::from_heap_object_heap_object(object);
            let metadata = MutablePage::from_heap_object(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
                object,
            );
            // Marking states.
            expect_false!(
                chunk.is_marking(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->IsMarking()",
                433
            );
            metadata.set_flag_non_executable(MemoryChunkFlag::INCREMENTAL_MARKING);
            expect_true!(
                chunk.is_marking(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->IsMarking()",
                435
            );
            metadata.clear_flag_non_executable(MemoryChunkFlag::INCREMENTAL_MARKING);
            expect_false!(
                chunk.is_marking(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->IsMarking()",
                437
            );
            // In young generation for TO space.
            expect_false!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                440
            );
            metadata.set_flag_non_executable(MemoryChunkFlag::TO_PAGE);
            expect_true!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                442
            );
            metadata.clear_flag_non_executable(MemoryChunkFlag::TO_PAGE);
            expect_false!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                444
            );
            // In young generation for FROM space.
            expect_false!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                447
            );
            metadata.set_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
            expect_true!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                449
            );
            metadata.clear_flag_non_executable(MemoryChunkFlag::FROM_PAGE);
            expect_false_2!(
                chunk.in_young_generation(),
                c"../../test/unittests/heap/spaces-unittest.cc",
                c"chunk->InYoungGeneration()",
                451
            );
        }
        heap.set_gc_state(HeapState::NOT_IN_GC);
    }
}

pub static SPACES_TEST_WRITE_BARRIERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_write_barriers_test_test_info() {
    *SPACES_TEST_WRITE_BARRIERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"WriteBarriers".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    399,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                399,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                399,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestWriteBarriersTest>(
                    TestFactoryImpl::<SpacesTestWriteBarriersTest>::new_spaces_test_write_barriers_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestWriteBarriersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_WRITE_BARRIERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestWriteBarriersTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestCodeRangeAddressReuseTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestCodeRangeAddressReuseTest, base: TestWithHeapInternals);

impl SpacesTestCodeRangeAddressReuseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(hint = CodeRangeAddressHint::construct());
        let base_alignment = NormalPage::PAGE_SIZE as usize;
        // Create code ranges.
        let code_range1 = hint.get_address_hint(100, base_alignment);
        check!(is_aligned(code_range1, base_alignment), c"IsAligned(code_range1, base_alignment)");
        let code_range2 = hint.get_address_hint(200, base_alignment);
        check!(is_aligned(code_range2, base_alignment), c"IsAligned(code_range2, base_alignment)");
        let code_range3 = hint.get_address_hint(100, base_alignment);
        check!(is_aligned(code_range3, base_alignment), c"IsAligned(code_range3, base_alignment)");
        // Since the addresses are random, we cannot check that they are different.

        // Free two code ranges.
        hint.notify_freed_code_range(code_range1, 100);
        hint.notify_freed_code_range(code_range2, 200);
        // The next two code ranges should reuse the freed addresses.
        let code_range4 = hint.get_address_hint(100, base_alignment);
        expect_eq!(
            code_range4.p(),
            code_range1.p(),
            usize,
            usize,
            c"code_range4",
            c"code_range1",
            c"../../test/unittests/heap/spaces-unittest.cc",
            475
        );
        let code_range5 = hint.get_address_hint(200, base_alignment);
        expect_eq!(
            code_range5.p(),
            code_range2.p(),
            usize,
            usize,
            c"code_range5",
            c"code_range2",
            c"../../test/unittests/heap/spaces-unittest.cc",
            477
        );
        // Free the third code range and check address reuse.
        hint.notify_freed_code_range(code_range3, 100);
        let code_range6 = hint.get_address_hint(100, base_alignment);
        expect_eq_2!(
            code_range6.p(),
            code_range3.p(),
            usize,
            usize,
            c"code_range6",
            c"code_range3",
            c"../../test/unittests/heap/spaces-unittest.cc",
            482
        );
    }
}

pub static SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_code_range_address_reuse_test_test_info() {
    *SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeRangeAddressReuse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 456)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 456), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 456), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestCodeRangeAddressReuseTest>(TestFactoryImpl::<SpacesTestCodeRangeAddressReuseTest>::new_spaces_test_code_range_address_reuse_test())).0).release().cast())
    };
}

impl SpacesTestCodeRangeAddressReuseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_CODE_RANGE_ADDRESS_REUSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestCodeRangeAddressReuseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Tests that FreeList::select_free_list_category_type returns what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFreeListCategoryTypeTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestFreeListSelectFreeListCategoryTypeTest, base: TestWithHeapInternals);

impl SpacesTestFreeListSelectFreeListCategoryTypeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(free_list = FreeList::construct(SmallBlocksMode::Allow));
        // Testing that all sizes below 256 bytes get assigned the correct category
        let mut size: usize = 0;
        while size <= FreeList::PRECISE_CATEGORY_MAX_SIZE {
            let mut cat = free_list.select_free_list_category_type(size);
            if cat == 0 {
                // If cat == 0, then we make sure that |size| doesn't fit in the 2nd
                // category.
                expect_lt_4!(
                    size.p(),
                    CATEGORIES_MIN.p()[1].p(),
                    c"size",
                    c"free_list.categories_min[1]",
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    495
                );
            } else {
                // Otherwise, size should fit in |cat|, but not in |cat+1|.
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_usize(c"free_list.categories_min[cat]".p(), c"size".p(), CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize), size.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                                498,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_lt_4!(
                    size.p(),
                    CATEGORIES_MIN.p().cast::<u32>().offset(cat.wrapping_add(1) as isize),
                    c"size",
                    c"free_list.categories_min[cat + 1]",
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    499
                );
            }
            size = size.wrapping_add(1);
        }
        // Testing every size above 256 would take long time, so test only some
        // "interesting cases": picking some number in the middle of the categories,
        // as well as at the categories' bounds.
        let mut cat = FIRST_CATEGORY + 1;
        while cat <= FreeList::LAST_CATEGORY {
            {
                rt::scoped!(vector<usize, allocator<usize>>, sizes = vector::<usize, allocator<usize>>::new());
                // Adding size less than this category's minimum
                sizes
                    .push_back_usize((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize)).wrapping_sub(8) as usize);
                // Adding size equal to this category's minimum
                sizes.push_back_usize(*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize) as usize);
                // Adding size greater than this category's minimum
                sizes
                    .push_back_usize((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize)).wrapping_add(8) as usize);
                // Adding size between this category's minimum and the next category
                if cat != FreeList::LAST_CATEGORY {
                    sizes.push_back_usize(
                        ((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize))
                            .wrapping_add(*CATEGORIES_MIN.p().cast::<u32>().offset((cat + 1) as isize))
                            / 2) as usize,
                    );
                }
                for size in rt::values(sizes.begin_mut().__i, sizes.end_mut().__i) {
                    let selected = free_list.select_free_list_category_type(size);
                    if selected == FreeList::LAST_CATEGORY {
                        // If selected == last_category, then we make sure that |size| indeeds
                        // fits in the last category.
                        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_usize(c"free_list.categories_min[selected]".p(), c"size".p(), CATEGORIES_MIN.p().cast::<u32>().offset(selected as isize), size.p()));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/heap/spaces-unittest.cc".p(),
                                    527,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    } else {
                        // Otherwise, size should fit in |selected|, but not in |selected+1|.
                        {
                            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_u32_usize(c"free_list.categories_min[selected]".p(), c"size".p(), CATEGORIES_MIN.p().cast::<u32>().offset(selected as isize), size.p()));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".p(),
                                        530,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        expect_lt_4!(
                            size.p(),
                            CATEGORIES_MIN.p().cast::<u32>().offset(selected.wrapping_add(1) as isize),
                            c"size",
                            c"free_list.categories_min[selected + 1]",
                            c"../../test/unittests/heap/spaces-unittest.cc",
                            531
                        );
                    }
                }
            }
            cat += 1;
        }
    }
}

pub static SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_free_list_select_free_list_category_type_test_test_info() {
    *SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeListSelectFreeListCategoryType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 486)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 486), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 486), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestFreeListSelectFreeListCategoryTypeTest>(TestFactoryImpl::<SpacesTestFreeListSelectFreeListCategoryTypeTest>::new_spaces_test_free_list_select_free_list_category_type_test())).0).release().cast())
    };
}

impl SpacesTestFreeListSelectFreeListCategoryTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_FREE_LIST_SELECT_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE));
        // Tests that FreeList::select_free_list_category_type returns what it should.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestFreeListSelectFreeListCategoryTypeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Tests that
/// FreeList::select_fast_allocation_free_list_category_type returns
/// what it should.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest, base: TestWithHeapInternals);

impl SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(free_list = FreeList::construct(SmallBlocksMode::Allow));
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            {
                rt::scoped!(vector<usize, allocator<usize>>, sizes = vector::<usize, allocator<usize>>::new());
                // Adding size less than this category's minimum
                sizes
                    .push_back_usize((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize)).wrapping_sub(8) as usize);
                // Adding size equal to this category's minimum
                sizes.push_back_usize(*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize) as usize);
                // Adding size greater than this category's minimum
                sizes
                    .push_back_usize((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize)).wrapping_add(8) as usize);
                // Adding size between this category's minimum and the next category
                if cat != FreeList::LAST_CATEGORY {
                    sizes.push_back_usize(
                        ((*CATEGORIES_MIN.p().cast::<u32>().offset(cat as isize))
                            .wrapping_add(*CATEGORIES_MIN.p().cast::<u32>().offset((cat + 1) as isize))
                            / 2) as usize,
                    );
                }
                for size in rt::values(sizes.begin_mut().__i, sizes.end_mut().__i) {
                    let selected = free_list.select_fast_allocation_free_list_category_type(size);
                    if size <= FreeList::TINY_OBJECT_MAX_SIZE {
                        // For tiny objects, the first category of the fast path should be
                        // chosen.
                        expect_true_2!(
                            selected == FreeList::FAST_PATH_FIRST_CATEGORY,
                            c"../../test/unittests/heap/spaces-unittest.cc",
                            c"selected == FreeList::kFastPathFirstCategory",
                            564
                        );
                    } else if size
                        >= (CATEGORIES_MIN.p()[FreeList::LAST_CATEGORY as usize] as usize)
                            .wrapping_sub(FreeList::FAST_PATH_OFFSET)
                    {
                        // For objects close to the minimum of the last category, the last
                        // category is chosen.
                        expect_eq_2!(
                            selected.p(),
                            LAST_CATEGORY_STATIC.p(),
                            i32,
                            i32,
                            c"selected",
                            c"FreeList::kLastCategory",
                            c"../../test/unittests/heap/spaces-unittest.cc",
                            569
                        );
                    } else {
                        // For other objects, the chosen category must satisfy that its minimum
                        // is at least |size|+1.85k.
                        {
                            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_u32_usize(c"free_list.categories_min[selected]".p(), c"size + FreeList::kFastPathOffset".p(), CATEGORIES_MIN.p().cast::<u32>().offset(selected as isize), Ptr::to(&mut size.wrapping_add(FreeList::FAST_PATH_OFFSET))));
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/heap/spaces-unittest.cc".p(),
                                        574,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        // And the smaller categoriy's minimum is less than |size|+1.85k
                        // (otherwise it would have been chosen instead).
                        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"free_list.categories_min[selected - 1]".p(), c"size + FreeList::kFastPathOffset".p(), CATEGORIES_MIN.p().cast::<u32>().offset(selected.wrapping_sub(1) as isize), Ptr::to(&mut size.wrapping_add(FreeList::FAST_PATH_OFFSET))));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/heap/spaces-unittest.cc".p(),
                                    578,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                }
            }
            cat += 1;
        }
    }
}

pub static SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_free_list_select_fast_allocation_free_list_category_type_test_test_info() {
    *SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"FreeListSelectFastAllocationFreeListCategoryType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 540)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 540), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 540), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest>(TestFactoryImpl::<SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest>::new_spaces_test_free_list_select_fast_allocation_free_list_category_type_test())).0).release().cast())
    };
}

impl SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_FREE_LIST_SELECT_FAST_ALLOCATION_FREE_LIST_CATEGORY_TYPE_TEST_VTABLE));
        // Tests that
        // FreeList::select_fast_allocation_free_list_category_type returns
        // what it should.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestFreeListSelectFastAllocationFreeListCategoryTypeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestAllocationObserverTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestAllocationObserverTest, base: TestWithHeapInternals);

impl SpacesTestAllocationObserverTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        test_allocation_observer(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().new_space(), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().allocator().new_space_allocator());
        // Old space is used but the code path is shared for all
        // classes inheriting from PagedSpace.
        test_allocation_observer::<PagedSpace>(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().old_space().cast(), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().allocator().old_space_allocator());
        test_allocation_observer_old_large_object_space(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().lo_space(), WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self).heap_mut().lo_space());
    }
}

pub static SPACES_TEST_ALLOCATION_OBSERVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_allocation_observer_test_test_info() {
    *SPACES_TEST_ALLOCATION_OBSERVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AllocationObserver".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    584,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                584,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                584,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestAllocationObserverTest>(
                    TestFactoryImpl::<SpacesTestAllocationObserverTest>::new_spaces_test_allocation_observer_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestAllocationObserverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_ALLOCATION_OBSERVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestAllocationObserverTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestInlineAllocationObserverCadenceTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestInlineAllocationObserverCadenceTest, base: TestWithHeapInternals);

impl SpacesTestInlineAllocationObserverCadenceTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        // Clear out any pre-existing garbage to make the test consistent
        // across snapshot/no-snapshot builds.
        self.invoke_major_gc();
        let new_space_allocator = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut()
        .allocator()
        .new_space_allocator();
        let mut observer1 = Observer::new(512);
        new_space_allocator.add_allocation_observer(observer1.p().cast());
        let mut observer2 = Observer::new(576);
        new_space_allocator.add_allocation_observer(observer2.p().cast());
        for _ in 0..512i32 {
            allocate_unaligned(
                new_space_allocator,
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)
                .heap_mut()
                .new_space()
                .cast(),
                32,
            );
        }
        new_space_allocator.remove_allocation_observer(observer1.p().cast());
        new_space_allocator.remove_allocation_observer(observer2.p().cast());
        check_eq!(observer1.count(), 32, c"observer1.count() == 32");
        check_eq!(observer2.count(), 28, c"observer2.count() == 28");
    }
}

pub static SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_inline_allocation_observer_cadence_test_test_info() {
    *SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"InlineAllocationObserverCadence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 601)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 601), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 601), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestInlineAllocationObserverCadenceTest>(TestFactoryImpl::<SpacesTestInlineAllocationObserverCadenceTest>::new_spaces_test_inline_allocation_observer_cadence_test())).0).release().cast())
    };
}

impl SpacesTestInlineAllocationObserverCadenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_INLINE_ALLOCATION_OBSERVER_CADENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestInlineAllocationObserverCadenceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestTrustedSpaceNullPageTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestTrustedSpaceNullPageTest, base: TestWithHeapInternals);

impl SpacesTestTrustedSpaceNullPageTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // Trusted space should have a reserved, inaccessible area at the start to
        // mitigate (compressed) nullptr dereference bugs.

        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        let trusted_space_base = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .isolate_group()
        .get_trusted_ptr_compr_cage_base();
        let size_of_reserved_area = (1 * MB) as usize;
        // Test that no objects are allocated in the reserved area.
        let trusted_space_allocator = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut()
        .allocator()
        .trusted_space_allocator();
        for _ in 0..64i32 {
            let allocation = allocate_unaligned(
                trusted_space_allocator,
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)
                .heap_mut()
                .trusted_space()
                .cast(),
                32,
            );
            check_ge!(allocation.address(), trusted_space_base, c"allocation.address() >= trusted_space_base");
            let offset = allocation.address().wrapping_sub(trusted_space_base);
            check_gt!(offset, size_of_reserved_area, c"offset > size_of_reserved_area");
        }
        // Test that the reserved area is inaccessible.
        let read_byte_at = |address: usize| rt::load_volatile(Ptr::new(address as *mut u8));
        let mut buf: u8 = 0;
        expect_death_if_supported!(
            buf = buf.wrapping_add(read_byte_at(trusted_space_base)),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"buf += ReadByteAt(trusted_space_base)",
            c"../../test/unittests/heap/spaces-unittest.cc",
            656
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(
                        c"buf += ReadByteAt(trusted_space_base + size_of_reserved_area - 1)".p(),
                        t,
                        c"../../test/unittests/heap/spaces-unittest.cc".p(),
                        658,
                        gtest_dt.p(),
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                buf = buf.wrapping_add(read_byte_at(
                                    trusted_space_base.wrapping_add(size_of_reserved_area).wrapping_sub(1),
                                ));
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/spaces-unittest.cc".p(),
                        658,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
        // Mostly just to prevent the compiler from optimizing away the memory loads.
        let _cmp = cmp_eq_impl_u8_3(buf, 0);
        rt::check!(_cmp, v8_fatal, c"buf == 0");
    }
}

pub static SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_trusted_space_null_page_test_test_info() {
    *SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrustedSpaceNullPage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    630,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                630,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                630,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestTrustedSpaceNullPageTest>(
                    TestFactoryImpl::<SpacesTestTrustedSpaceNullPageTest>::new_spaces_test_trusted_space_null_page_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestTrustedSpaceNullPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_TRUSTED_SPACE_NULL_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestTrustedSpaceNullPageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMutablePageTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestMutablePageTest, base: TestWithHeapInternals);

impl SpacesTestMutablePageTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(safepoint = IsolateSafepointScope::construct(heap));
        let page_allocator = get_platform_page_allocator();
        let mut area_size: usize = 0;
        for _ in 0..100i32 {
            area_size =
                round_up_value_u32(pseudorandom_area_size(), page_allocator.commit_page_size() as isize) as usize;
            let code_range_size = (32 * MB) as usize;
            // When the sandbox is enabled, the code assumes that there's only a single
            // code range for easy metadata lookup, so use the process wide code range
            // in this case.
            let code_range = IsolateGroup::current().ensure_code_range(code_range_size);
            let bounded_page_allocator = code_range.page_allocator();
            verify_memory_chunk(
                isolate,
                bounded_page_allocator.cast(),
                area_size,
                Executability::EXECUTABLE,
                heap.code_lo_space().cast(),
            );
            verify_memory_chunk(
                isolate,
                bounded_page_allocator.cast(),
                area_size,
                Executability::NOT_EXECUTABLE,
                heap.lo_space().cast(),
            );
        }
    }
}

pub static SPACES_TEST_MUTABLE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_mutable_page_test_test_info() {
    *SPACES_TEST_MUTABLE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MutablePage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    664,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                664,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                664,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestMutablePageTest>(
                    TestFactoryImpl::<SpacesTestMutablePageTest>::new_spaces_test_mutable_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestMutablePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_MUTABLE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestMutablePageTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestMemoryAllocatorTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestMemoryAllocatorTest, base: TestWithHeapInternals);

impl SpacesTestMemoryAllocatorTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, heap.max_reserved(), Ptr::null())
        );
        let memory_allocator = test_allocator_scope.allocator();
        let mut total_pages: i32 = 0;
        rt::object!(faked_space = OldSpace::construct(heap));
        check!(faked_space.first_page_mut().is_null(), c"!faked_space.first_page()");
        check!(faked_space.last_page_mut().is_null(), c"!faked_space.last_page()");
        let first_page =
            memory_allocator.allocate_page(AllocationMode::Regular, faked_space.cast(), Executability::NOT_EXECUTABLE);
        assert_ne!(
            Ptr::to(&mut Ptr::null()),
            first_page.p(),
            NormalPage,
            c"first_page",
            c"../../test/unittests/heap/spaces-unittest.cc",
            738
        );
        faked_space.memory_chunk_list().push_back(first_page.cast());
        check_null!(first_page.next_page_mut(), c"(first_page->next_page()) == nullptr");
        total_pages = total_pages.wrapping_add(1);
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = p.owner() == faked_space.cast();
            rt::check!(_cmp, v8_fatal, c"p->owner() == &faked_space");
            p = p.next_page_mut();
        }
        // Again, we should get n or n - 1 pages.
        let other =
            memory_allocator.allocate_page(AllocationMode::Regular, faked_space.cast(), Executability::NOT_EXECUTABLE);
        total_pages = total_pages.wrapping_add(1);
        faked_space.memory_chunk_list().push_back(other.cast());
        let mut page_count: i32 = 0;
        let mut p = first_page;
        while !p.is_null() {
            let _cmp = p.owner() == faked_space.cast();
            rt::check!(_cmp, v8_fatal, c"p->owner() == &faked_space");
            page_count = page_count.wrapping_add(1);
            p = p.next_page_mut();
        }
        check_eq!(total_pages, page_count, c"total_pages == page_count");
        let second_page = first_page.next_page_mut();
        check_not_null!(second_page, c"(second_page) != nullptr");
        // OldSpace's destructor will tear down the space and free up all pages.
    }
}

pub static SPACES_TEST_MEMORY_ALLOCATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_memory_allocator_test_test_info() {
    *SPACES_TEST_MEMORY_ALLOCATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MemoryAllocator".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    725,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                725,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                725,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestMemoryAllocatorTest>(
                    TestFactoryImpl::<SpacesTestMemoryAllocatorTest>::new_spaces_test_memory_allocator_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestMemoryAllocatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_MEMORY_ALLOCATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestMemoryAllocatorTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestComputeDiscardMemoryAreasTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestComputeDiscardMemoryAreasTest, base: TestWithHeapInternals);

impl SpacesTestComputeDiscardMemoryAreasTest {
    pub unsafe fn test_body(&self) {
        let page_size = MemoryAllocator::get_commit_page_size() as usize;
        let mut discard_area = Sweeper::compute_discard_memory_area(0, 0);
        check!(!discard_area.to_bool_2(), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(0, page_size);
        check_eq_3!(discard_area.arrow_mut_2().begin(), 0, c"discard_area->begin() == 0");
        check_eq!(discard_area.arrow_mut_2().size(), page_size, c"discard_area->size() == page_size");
        discard_area = Sweeper::compute_discard_memory_area(page_size, 2usize.wrapping_mul(page_size));
        check_eq!(discard_area.arrow_mut_2().begin(), page_size, c"discard_area->begin() == page_size");
        check_eq!(discard_area.arrow_mut_2().size(), page_size, c"discard_area->size() == page_size");
        discard_area = Sweeper::compute_discard_memory_area(
            page_size.wrapping_sub(TAGGED_SIZE as usize),
            2usize.wrapping_mul(page_size),
        );
        check_eq!(discard_area.arrow_mut_2().begin(), page_size, c"discard_area->begin() == page_size");
        check_eq!(discard_area.arrow_mut_2().size(), page_size, c"discard_area->size() == page_size");
        discard_area = Sweeper::compute_discard_memory_area(
            page_size,
            2usize.wrapping_mul(page_size).wrapping_add(TAGGED_SIZE as usize),
        );
        check_eq!(discard_area.arrow_mut_2().begin(), page_size, c"discard_area->begin() == page_size");
        check_eq!(discard_area.arrow_mut_2().size(), page_size, c"discard_area->size() == page_size");
        discard_area = Sweeper::compute_discard_memory_area(page_size, page_size);
        check!(!discard_area.to_bool_2(), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_add(page_size / 2));
        check!(!discard_area.to_bool_2(), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_add(page_size / 4));
        check!(!discard_area.to_bool_2(), c"!discard_area");
        discard_area = Sweeper::compute_discard_memory_area(page_size / 2, page_size.wrapping_mul(3));
        check_eq!(discard_area.arrow_mut_2().begin(), page_size, c"discard_area->begin() == page_size");
        check_eq!(
            discard_area.arrow_mut_2().size(),
            page_size.wrapping_mul(2),
            c"discard_area->size() == page_size * 2"
        );
    }
}

pub static SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_compute_discard_memory_areas_test_test_info() {
    *SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ComputeDiscardMemoryAreas".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 766)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 766), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 766), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestComputeDiscardMemoryAreasTest>(TestFactoryImpl::<SpacesTestComputeDiscardMemoryAreasTest>::new_spaces_test_compute_discard_memory_areas_test())).0).release().cast())
    };
}

impl SpacesTestComputeDiscardMemoryAreasTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_COMPUTE_DISCARD_MEMORY_AREAS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestComputeDiscardMemoryAreasTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestSemiSpaceNewSpaceTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestSemiSpaceNewSpaceTest, base: TestWithHeapInternals);

impl SpacesTestSemiSpaceNewSpaceTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, heap.max_reserved(), Ptr::null())
        );
        let memory_allocator = test_allocator_scope.allocator();
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(unique_ptr<SemiSpaceNewSpace, default_delete<SemiSpaceNewSpace>>, new_space = make_unique_semi_space_new_space(heap, heap.initial_semi_space_size(), heap.initial_semi_space_size(), heap.initial_semi_space_size()));
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                heap.main_thread_local_heap(),
                new_space.get().cast(),
                MainAllocator::NEW_GENERATION,
                allocation_info.p()
            )
        );
        check_4!(new_space.maximum_capacity(), c"new_space->MaximumCapacity()");
        let mut successful_allocations: usize = 0;
        while new_space.available() >= MAX_REGULAR_HEAP_OBJECT_SIZE as usize {
            let allocation = allocator.allocate_raw(
                SafeHeapObjectSize::new(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
            check!(new_space.contains(ho), c"new_space->Contains(ho)");
        }
        check_lt_2!(0, successful_allocations, c"0 < successful_allocations");
        new_space.reset::<(), (), (), ()>(Ptr::null());
        memory_allocator.release_pooled_chunks_immediately();
    }
}

pub static SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_semi_space_new_space_test_test_info() {
    *SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SemiSpaceNewSpace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    808,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                808,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                808,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestSemiSpaceNewSpaceTest>(
                    TestFactoryImpl::<SpacesTestSemiSpaceNewSpaceTest>::new_spaces_test_semi_space_new_space_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestSemiSpaceNewSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_SEMI_SPACE_NEW_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestSemiSpaceNewSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestPagedNewSpaceTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestPagedNewSpaceTest, base: TestWithHeapInternals);

impl SpacesTestPagedNewSpaceTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, heap.max_reserved(), Ptr::null())
        );
        let memory_allocator = test_allocator_scope.allocator();
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(unique_ptr<PagedNewSpace, default_delete<PagedNewSpace>>, new_space = make_unique_paged_new_space(heap, heap.initial_semi_space_size(), heap.initial_semi_space_size(), heap.initial_semi_space_size()));
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                heap.main_thread_local_heap(),
                new_space.get().cast(),
                MainAllocator::NEW_GENERATION,
                allocation_info.p()
            )
        );
        self.grow_new_space_to_maximum_capacity();
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = allocator.allocate_raw(
                SafeHeapObjectSize::new(MAX_REGULAR_HEAP_OBJECT_SIZE as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
            check!(new_space.contains(ho), c"new_space->Contains(ho)");
        }
        check_lt_2!(0, successful_allocations, c"0 < successful_allocations");
        new_space.reset::<(), (), (), ()>(Ptr::null());
        memory_allocator.release_pooled_chunks_immediately();
    }
}

pub static SPACES_TEST_PAGED_NEW_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_paged_new_space_test_test_info() {
    *SPACES_TEST_PAGED_NEW_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PagedNewSpace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    840,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                840,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                840,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestPagedNewSpaceTest>(
                    TestFactoryImpl::<SpacesTestPagedNewSpaceTest>::new_spaces_test_paged_new_space_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestPagedNewSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_PAGED_NEW_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestPagedNewSpaceTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldSpaceTest {
    pub base: WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>,
}

rt::derives!(SpacesTestWithSmallHeapOldSpaceTest, base: WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>);

impl SpacesTestWithSmallHeapOldSpaceTest {
    pub unsafe fn test_body(&self) {
        let isolate = self.i_isolate();
        let heap = isolate.heap_mut();
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, heap.max_reserved(), Ptr::null())
        );
        let mut allocation_info = LinearAllocationArea::new();
        rt::scoped!(unique_ptr<OldSpace, default_delete<OldSpace>>, old_space = make_unique_old_space(heap));
        rt::object!(
            allocator = MainAllocator::construct_with_local_heap(
                heap.main_thread_local_heap(),
                old_space.get().cast(),
                MainAllocator::OLD_GENERATION,
                allocation_info.p()
            )
        );
        let obj_size = MAX_REGULAR_HEAP_OBJECT_SIZE;
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = allocator.allocate_raw(
                SafeHeapObjectSize::new(obj_size as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            let ho = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
            check!(old_space.contains(TaggedObject::from_tagged_impl(ho.base)), c"old_space->Contains(ho)");
        }
        check_lt_2!(0, successful_allocations, c"0 < successful_allocations");
    }
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_with_small_heap_old_space_test_test_info() {
    *SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTestWithSmallHeap".p(), rt::zeroed!(allocator<i8>))).0), c"OldSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 873)).0), get_type_id_with_small_heap_flags_mixin(), SuiteApiResolver::<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 873), SuiteApiResolver::<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 873), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestWithSmallHeapOldSpaceTest>(TestFactoryImpl::<SpacesTestWithSmallHeapOldSpaceTest>::new_spaces_test_with_small_heap_old_space_test())).0).release().cast())
    };
}

impl SpacesTestWithSmallHeapOldSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_WITH_SMALL_HEAP_OLD_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::destroy(self);
    }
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
    type_info: ptr::null(),
    slots: SpacesTestWithSmallHeapOldSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    pub base: WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>,
}

rt::derives!(SpacesTestWithSmallHeapOldLargeObjectSpaceTest, base: WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>);

impl SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    pub unsafe fn test_body(&self) {
        let isolate = self.i_isolate();
        let heap = isolate.heap_mut();
        rt::scoped!(unique_ptr<OldLargeObjectSpace, default_delete<OldLargeObjectSpace>>, lo = make_unique_old_large_object_space(heap));
        // Handles must not outlive the detached space they point into.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let lo_size = NormalPage::PAGE_SIZE;
        let map = Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_double_array_map());
        let mut successful_allocations: usize = 0;
        loop {
            let allocation = lo.allocate_raw(heap.main_thread_local_heap(), lo_size, AllocationHint::new());
            if allocation.is_failure() {
                break;
            }
            successful_allocations = successful_allocations.wrapping_add(1);
            let obj = TaggedObject::from_tagged_impl(allocation.to_object_checked().base);
            check!(is_heap_object(obj), c"IsHeapObject(obj)");
            let ho = cast::<HeapObject, Object, _, TaggedHeapObject>(obj);
            check!(lo.contains(ho), c"lo->Contains(ho)");
            check_eq!(
                0,
                MainAllocator::get_fill_to_align(ho.address(), AllocationAlignment::TaggedAligned),
                c"0 == MainAllocator::GetFillToAlign(ho.address(), kTaggedAligned)"
            );
            // All large objects have the same alignment because they start at the
            // same offset within a page. Fixed double arrays have the most strict
            // alignment requirements.
            check_eq!(0, MainAllocator::get_fill_to_align(ho.address(), HeapObject::required_alignment(lo.identity(), map)), c"0 == MainAllocator::GetFillToAlign( ho.address(), HeapObject::RequiredAlignment(lo->identity(), map))");
            <DirectHandle<HeapObject>>::with_object_heap_object(ho, isolate);
        }
        check_lt_2!(0, successful_allocations, c"0 < successful_allocations");
        check!(!lo.is_empty(), c"!lo->IsEmpty()");
        check!(
            lo.allocate_raw(heap.main_thread_local_heap(), lo_size, AllocationHint::new()).is_failure(),
            c"lo->AllocateRaw(heap->main_thread_local_heap(), lo_size, AllocationHint()) .IsFailure()"
        );
    }
}

pub static SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_with_small_heap_old_large_object_space_test_test_info() {
    *SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTestWithSmallHeap".p(), rt::zeroed!(allocator<i8>))).0), c"OldLargeObjectSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 899)).0), get_type_id_with_small_heap_flags_mixin(), SuiteApiResolver::<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 899), SuiteApiResolver::<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 899), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestWithSmallHeapOldLargeObjectSpaceTest>(TestFactoryImpl::<SpacesTestWithSmallHeapOldLargeObjectSpaceTest>::new_spaces_test_with_small_heap_old_large_object_space_test())).0).release().cast())
    };
}

impl SpacesTestWithSmallHeapOldLargeObjectSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_WITH_SMALL_HEAP_OLD_LARGE_OBJECT_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::destroy(self);
    }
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
    type_info: ptr::null(),
    slots: SpacesTestWithSmallHeapOldLargeObjectSpaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestSizeOfInitialHeapTest, base: TestWithHeapInternals);

impl SpacesTestSizeOfInitialHeapTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        // Bootstrapping without a snapshot causes more allocations.
        if !isolate.snapshot_available() {
            return;
        }
        rt::object!(manual_gc_scope = ManualGCScope::construct(isolate));
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        // Skip this test on the custom snapshot builder.
        if !Ptr::to(&mut context.global().get(
            context,
            Local::from_local(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::new_string(self, c"assertEquals".p())),
        ))
        .to_local_checked()
        .is_undefined()
        {
            return;
        }
        // Initial size of LO_SPACE
        let initial_lo_space = isolate.heap_mut().lo_space().size();
        let max_initial_size_per_space = (2 * MB) as usize;
        // Freshly initialized VM gets by with the snapshot size (which is below
        // kMaxInitialSizePerSpace per space).
        let heap = isolate.heap_mut();
        let mut i = AllocationSpace::FIRST_GROWABLE_PAGED_SPACE as i32;
        while i <= AllocationSpace::LAST_GROWABLE_PAGED_SPACE as i32 {
            'next: {
                if heap.paged_space(i).is_null() {
                    break 'next;
                }
                // Debug code can be very large, so skip CODE_SPACE if we are generating it.
                if i == AllocationSpace::CODE_SPACE as i32 && FlagValues::DEBUG_CODE.to_value() {
                    break 'next;
                }
                // Check that the initial heap is also below the limit.
                check_le!(
                    heap.paged_space(i).committed_memory(),
                    max_initial_size_per_space,
                    c"heap->paged_space(i)->CommittedMemory() <= kMaxInitialSizePerSpace"
                );
            }
            i += 1;
        }
        WithInternalIsolateMixinWithCppHeap::run_js_object(self, c"/*empty*/".p());
        // No large objects required to perform the above steps.
        check_eq!(
            initial_lo_space,
            isolate.heap_mut().lo_space().size(),
            c"initial_lo_space == static_cast<size_t>(isolate->heap()->lo_space()->Size())"
        );
    }
}

pub static SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_size_of_initial_heap_test_test_info() {
    *SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SizeOfInitialHeap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    943,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                943,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                943,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestSizeOfInitialHeapTest>(
                    TestFactoryImpl::<SpacesTestSizeOfInitialHeapTest>::new_spaces_test_size_of_initial_heap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestSizeOfInitialHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_SIZE_OF_INITIAL_HEAP_TEST_VTABLE));
        // The test verifies that committed size of a space is less then some threshold.
        // Debug builds pull in all sorts of additional instrumentation that increases
        // heap sizes. E.g. CSA_DCHECK creates on-heap strings for error messages. These
        // messages are also not stable if files are moved and modified during the build
        // process (jumbo builds).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestSizeOfInitialHeapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress777177Test {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestRegress777177Test, base: TestWithHeapInternals);

impl SpacesTestRegress777177Test {
    pub unsafe fn test_body(&self) {
        rt::object!(save_flags = SaveFlags::construct());
        V8_FLAGS.stress_concurrent_allocation.set(false); // For simulate_full_space.
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        let heap = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .heap_mut();
        let old_space = heap.old_space();
        let old_space_allocator = heap.allocator().old_space_allocator();
        let mut observer = Observer::new(128);
        old_space_allocator.free_linear_allocation_area();
        old_space_allocator.add_allocation_observer(observer.p().cast());
        let area_size = old_space.area_size();
        let max_object_size = MAX_REGULAR_HEAP_OBJECT_SIZE;
        let filler_size = area_size.wrapping_sub(max_object_size);
        {
            // Ensure a new linear allocation area on a fresh page.
            let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(heap));
            TestWithHeapInternals::simulate_full_space(old_space.cast());
            let result = old_space_allocator.allocate_raw(
                SafeHeapObjectSize::new(filler_size as u32),
                AllocationAlignment::TaggedAligned,
                AllocationOrigin::Runtime,
                AllocationHint::new(),
            );
            let obj = result.to_object_checked();
            heap.create_filler_object_at(
                obj.address(),
                filler_size,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
        }
        // Allocate all bytes of the linear allocation area. This moves top and
        // top_on_previous_step to the next page.
        let result = old_space_allocator.allocate_raw(
            SafeHeapObjectSize::new(max_object_size as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        // Simulate allocation folding moving the top pointer back.
        old_space_allocator.reset_lab(
            obj.address(),
            heap.allocator().old_space_allocator().limit(),
            heap.allocator().old_space_allocator().limit(),
        );
        // This triggers assert in crbug.com/777177.
        let result = old_space_allocator.allocate_raw(
            SafeHeapObjectSize::new(filler_size as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        heap.create_filler_object_at(obj.address(), filler_size, ClearFreedMemoryMode::new(false), optional_2::new());
        old_space_allocator.remove_allocation_observer(observer.p().cast());
    }
}

pub static SPACES_TEST_REGRESS777177_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_regress777177_test_test_info() {
    *SPACES_TEST_REGRESS777177_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress777177".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    992,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                992,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                992,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestRegress777177Test>(
                    TestFactoryImpl::<SpacesTestRegress777177Test>::new_spaces_test_regress777177_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestRegress777177Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_REGRESS777177_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestRegress777177TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestRegress791582Test {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestRegress791582Test, base: TestWithHeapInternals);

impl SpacesTestRegress791582Test {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        let new_space_allocator = heap.allocator().new_space_allocator();
        self.grow_new_space_to_maximum_capacity();
        let until_page_end = heap.new_space_limit().wrapping_sub(heap.new_space_top()) as i32;
        if !is_aligned_i32_i32(until_page_end, TAGGED_SIZE) {
            // The test works if the size of allocation area size is a multiple of
            // pointer size. This is usually the case unless some allocation observer
            // is already active (e.g. incremental marking observer).
            return;
        }
        let mut observer = Observer::new(128);
        new_space_allocator.free_linear_allocation_area();
        new_space_allocator.add_allocation_observer(observer.p().cast());
        let result = new_space_allocator.allocate_raw(
            SafeHeapObjectSize::new(until_page_end as u32),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        heap.create_filler_object_at(
            obj.address(),
            until_page_end,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        // Simulate allocation folding moving the top pointer back.
        let new_space = isolate.isolate_data_mut().new_allocation_info();
        *new_space.top_address().m() = obj.address();
        // This triggers assert in crbug.com/791582
        let result = new_space_allocator.allocate_raw(
            SafeHeapObjectSize::new(256),
            AllocationAlignment::TaggedAligned,
            AllocationOrigin::Runtime,
            AllocationHint::new(),
        );
        let obj = result.to_object_checked();
        heap.create_filler_object_at(obj.address(), 256, ClearFreedMemoryMode::new(false), optional_2::new());
        new_space_allocator.remove_allocation_observer(observer.p().cast());
    }
}

pub static SPACES_TEST_REGRESS791582_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_regress791582_test_test_info() {
    *SPACES_TEST_REGRESS791582_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress791582".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1042,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1042,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1042,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestRegress791582Test>(
                    TestFactoryImpl::<SpacesTestRegress791582Test>::new_spaces_test_regress791582_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestRegress791582Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_REGRESS791582_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: SpacesTestRegress791582TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestNoMemoryForNewPageTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestNoMemoryForNewPageTest, base: TestWithHeapInternals);

impl SpacesTestNoMemoryForNewPageTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = isolate.heap_mut();
        // Memory allocator that will fail to allocate any pages.
        let mut failing_allocator = FailingPageAllocator::new();
        rt::object!(
            test_allocator_scope = TestMemoryAllocatorScope::construct(isolate, 0, failing_allocator.p().cast())
        );
        let memory_allocator = test_allocator_scope.allocator();
        rt::object!(faked_space = OldSpace::construct(heap));
        let page =
            memory_allocator.allocate_page(AllocationMode::Regular, faked_space.cast(), Executability::NOT_EXECUTABLE);
        check_null!(page, c"(page) == nullptr");
    }
}

pub static SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_no_memory_for_new_page_test_test_info() {
    *SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoMemoryForNewPage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1087,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1087,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1087,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestNoMemoryForNewPageTest>(
                    TestFactoryImpl::<SpacesTestNoMemoryForNewPageTest>::new_spaces_test_no_memory_for_new_page_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestNoMemoryForNewPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_NO_MEMORY_FOR_NEW_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestNoMemoryForNewPageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsOnePageTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestReadOnlySpaceMetricsOnePageTest, base: TestWithHeapInternals);

impl SpacesTestReadOnlySpaceMetricsOnePageTest {
    pub unsafe fn test_body(&self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(self.heap()));
        let faked_space = scope.space();
        // Initially no memory.
        check_eq_3!(faked_space.size(), 0, c"faked_space->Size() == 0");
        check_eq_3!(faked_space.capacity(), 0, c"faked_space->Capacity() == 0");
        check_eq_3!(faked_space.committed_memory(), 0, c"faked_space->CommittedMemory() == 0");
        check_eq_3!(faked_space.committed_physical_memory(), 0, c"faked_space->CommittedPhysicalMemory() == 0");
        faked_space.allocate_raw(16, AllocationAlignment::TaggedAligned);
        faked_space.shrink_pages();
        faked_space.seal(SealMode::DoNotDetachFromHeap);
        // Allocated objects size.
        check_eq_3!(faked_space.size(), 16, c"faked_space->Size() == 16");
        let committed_memory = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(faked_space.size()),
            MemoryAllocator::get_commit_page_size(),
        );
        // Amount of OS allocated memory.
        check_eq!(
            faked_space.committed_memory(),
            committed_memory,
            c"faked_space->CommittedMemory() == committed_memory"
        );
        check_eq!(
            faked_space.committed_physical_memory(),
            committed_memory,
            c"faked_space->CommittedPhysicalMemory() == committed_memory"
        );
        // Capacity will be one OS page minus the page header.
        check_eq!(
            faked_space.capacity(),
            committed_memory.wrapping_sub(MemoryChunkLayout::object_start_offset_in_data_page()),
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_one_page_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlySpaceMetrics_OnePage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1102)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1102), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestReadOnlySpaceMetricsOnePageTest>(TestFactoryImpl::<SpacesTestReadOnlySpaceMetricsOnePageTest>::new_spaces_test_read_only_space_metrics_one_page_test())).0).release().cast())
    };
}

impl SpacesTestReadOnlySpaceMetricsOnePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_READ_ONLY_SPACE_METRICS_ONE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsOnePageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest, base: TestWithHeapInternals);

impl SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    pub unsafe fn test_body(&self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(self.heap()));
        let faked_space = scope.space();
        // Initially no memory.
        check_eq_3!(faked_space.size(), 0, c"faked_space->Size() == 0");
        check_eq_3!(faked_space.capacity(), 0, c"faked_space->Capacity() == 0");
        check_eq_3!(faked_space.committed_memory(), 0, c"faked_space->CommittedMemory() == 0");
        check_eq_3!(faked_space.committed_physical_memory(), 0, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object just under an OS page in size.
        let object_size = (MemoryAllocator::get_commit_page_size() as i32).wrapping_sub(API_TAGGED_SIZE);
        let expected_alignment = DOUBLE_SIZE;
        let mut object = faked_space.allocate_raw(object_size, AllocationAlignment::DoubleAligned).to_object_checked();
        check_eq_3!(object.address() % expected_alignment as usize, 0, c"object.address() % kExpectedAlignment == 0");
        object = faked_space.allocate_raw(object_size, AllocationAlignment::DoubleAligned).to_object_checked();
        check_eq_3!(object.address() % expected_alignment as usize, 0, c"object.address() % kExpectedAlignment == 0");
        // Calculate size of allocations based on area_start.
        let area_start = (*faked_space.pages().back()).get_area_start();
        let mut top = round_up_usize(area_start, expected_alignment as isize).wrapping_add(object_size as usize);
        top = round_up_usize(top, expected_alignment as isize).wrapping_add(object_size as usize);
        let expected_size = top.wrapping_sub(area_start);
        faked_space.shrink_pages();
        faked_space.seal(SealMode::DoNotDetachFromHeap);
        // Allocated objects size may will contain 4 bytes of padding on 32-bit or
        // with pointer compression.
        check_eq!(faked_space.size(), expected_size, c"faked_space->Size() == expected_size");
        let committed_memory = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(faked_space.size()),
            MemoryAllocator::get_commit_page_size(),
        );
        check_eq!(
            faked_space.committed_memory(),
            committed_memory,
            c"faked_space->CommittedMemory() == committed_memory"
        );
        check_eq!(
            faked_space.committed_physical_memory(),
            committed_memory,
            c"faked_space->CommittedPhysicalMemory() == committed_memory"
        );
        // Capacity will be 3 OS pages minus the page header.
        check_eq!(
            faked_space.capacity(),
            committed_memory.wrapping_sub(MemoryChunkLayout::object_start_offset_in_data_page()),
            c"faked_space->Capacity() == committed_memory - MemoryChunkLayout::ObjectStartOffsetInDataPage()"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_aligned_allocations_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlySpaceMetrics_AlignedAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1136)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1136), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestReadOnlySpaceMetricsAlignedAllocationsTest>(TestFactoryImpl::<SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest>::new_spaces_test_read_only_space_metrics_aligned_allocations_test())).0).release().cast())
    };
}

impl SpacesTestReadOnlySpaceMetricsAlignedAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_READ_ONLY_SPACE_METRICS_ALIGNED_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsAlignedAllocationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestReadOnlySpaceMetricsTwoPagesTest, base: TestWithHeapInternals);

impl SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    pub unsafe fn test_body(&self) {
        // Create a read-only space and allocate some memory, shrink the pages and
        // check the allocated object size is as expected.

        rt::object!(scope = ReadOnlySpaceScope::construct(self.heap()));
        let faked_space = scope.space();
        // Initially no memory.
        check_eq_3!(faked_space.size(), 0, c"faked_space->Size() == 0");
        check_eq_3!(faked_space.capacity(), 0, c"faked_space->Capacity() == 0");
        check_eq_3!(faked_space.committed_memory(), 0, c"faked_space->CommittedMemory() == 0");
        check_eq_3!(faked_space.committed_physical_memory(), 0, c"faked_space->CommittedPhysicalMemory() == 0");
        // Allocate an object that's too big to have more than one on a page.

        let object_size = round_up_value_i32(
            (MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE) / 2 + 16) as i32,
            TAGGED_SIZE as isize,
        );
        let _cmp = cmp_gt_impl(
            object_size.wrapping_mul(2),
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE),
        );
        rt::check!(_cmp, v8_fatal, c"object_size * 2 > MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE)");
        faked_space.allocate_raw(object_size, AllocationAlignment::TaggedAligned);
        // Then allocate another so it expands the space to two pages.
        faked_space.allocate_raw(object_size, AllocationAlignment::TaggedAligned);
        faked_space.shrink_pages();
        faked_space.seal(SealMode::DoNotDetachFromHeap);
        // Allocated objects size.
        check_eq_3!(faked_space.size(), object_size.wrapping_mul(2), c"faked_space->Size() == object_size * 2");
        // Amount of OS allocated memory.
        let committed_memory_per_page = round_up_usize(
            MemoryChunkLayout::object_start_offset_in_data_page().wrapping_add(object_size as usize),
            MemoryAllocator::get_commit_page_size(),
        );
        check_eq!(
            faked_space.committed_memory(),
            2usize.wrapping_mul(committed_memory_per_page),
            c"faked_space->CommittedMemory() == 2 * committed_memory_per_page"
        );
        check_eq!(
            faked_space.committed_physical_memory(),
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
        check_eq!(
            faked_space.capacity(),
            2usize.wrapping_mul(capacity_per_page),
            c"faked_space->Capacity() == 2 * capacity_per_page"
        );
    }
}

pub static SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_read_only_space_metrics_two_pages_test_test_info() {
    *SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlySpaceMetrics_TwoPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1187)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1187), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestReadOnlySpaceMetricsTwoPagesTest>(TestFactoryImpl::<SpacesTestReadOnlySpaceMetricsTwoPagesTest>::new_spaces_test_read_only_space_metrics_two_pages_test())).0).release().cast())
    };
}

impl SpacesTestReadOnlySpaceMetricsTwoPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_READ_ONLY_SPACE_METRICS_TWO_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestReadOnlySpaceMetricsTwoPagesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestPreparedPagesTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestPreparedPagesTest, base: TestWithHeapInternals);

impl SpacesTestPreparedPagesTest {
    pub unsafe fn test_body(&self) {
        let pool = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            .isolate_group()
            .memory_pool();
        let allocator = self.heap().memory_allocator_mut();
        if pool.is_null()
            || V8_FLAGS.single_threaded.to_value()
            || V8_FLAGS.memory_pool_timeout.to_value() == 0
            || V8::get_current_platform().number_of_worker_threads() < 2
        {
            return;
        }
        let wait_for_pages = move |count: usize| {
            while pool.get_total_count() < count {
                OS::sleep(TimeDelta::from_milliseconds(1));
            }
        };
        pool.release_all_immediately();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.get_total_count()),
            u32,
            usize,
            c"0u",
            c"pool->GetTotalCount()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1628
        );
        // They belong to no isolate.
        pool.prepare_pages(3);
        wait_for_pages(3);
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut pool.get_shared_count()),
            u32,
            usize,
            c"3u",
            c"pool->GetSharedCount()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1633
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut pool
                    .get_count(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self))
            ),
            u32,
            usize,
            c"0u",
            c"pool->GetCount(isolate())",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1634
        );
        // The old space takes them first. It can use them like any other page.
        rt::scoped!(
            vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
            pages = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new()
        );
        {
            let mut t = rt::room!([i32; 4]);
            *t.p().cast::<i32>().m() = 2;
            *t.p().cast::<i32>().add(1).m() = 1;
            *t.p().cast::<i32>().add(2).m() = 0;
            *t.p().cast::<i32>().add(3).m() = 0;
            let range = initializer_list::<i32>::of(t.p().raw());
            for at_1 in rt::each(range.begin(), range.end()) {
                let left = *at_1 as usize;
                let page = allocator.allocate_page(
                    AllocationMode::TryDelayedAndPooled,
                    self.heap().old_space().cast(),
                    Executability::NOT_EXECUTABLE,
                );
                assert_ne!(
                    Ptr::to(&mut Ptr::null()),
                    page.p(),
                    NormalPage,
                    c"page",
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    1642
                );
                expect_eq!(
                    left.p(),
                    Ptr::to(&mut pool.get_total_count()),
                    usize,
                    usize,
                    c"left",
                    c"pool->GetTotalCount()",
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    1643
                );
                expect_true!(
                    page.is_liveness_clear(),
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    c"page->IsLivenessClear()",
                    1644
                );
                expect_true!(
                    page.contains(page.area_start()),
                    c"../../test/unittests/heap/spaces-unittest.cc",
                    c"page->Contains(page->area_start())",
                    1645
                );
                pages.push_back_copy(page);
            }
        }
        for page in rt::values(pages.begin_mut().__i, pages.end_mut().__i) {
            allocator.free(MemoryAllocatorFreeMode::Immediately, page.cast());
        }
        // However much was taken, not more than 16 MB are prepared.
        pool.prepare_pages(1000);
        let max_pages = (16 * MB / NormalPage::PAGE_SIZE) as usize;
        wait_for_pages(max_pages);
        OS::sleep(TimeDelta::from_milliseconds(10));
        expect_eq!(
            max_pages.p(),
            Ptr::to(&mut pool.get_total_count()),
            usize,
            usize,
            c"kMaxPages",
            c"pool->GetTotalCount()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1657
        );
        pool.release_all_immediately();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut pool.get_total_count()),
            u32,
            usize,
            c"0u",
            c"pool->GetTotalCount()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1659
        );
    }
}

pub static SPACES_TEST_PREPARED_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_spaces_test_prepared_pages_test_test_info() {
    *SPACES_TEST_PREPARED_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PreparedPages".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/spaces-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1615,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1615,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/spaces-unittest.cc".p(),
                1615,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSpacesTestPreparedPagesTest>(
                    TestFactoryImpl::<SpacesTestPreparedPagesTest>::new_spaces_test_prepared_pages_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SpacesTestPreparedPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPACES_TEST_PREPARED_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestPreparedPagesTestVtable {
    pub destroy: unsafe fn(*mut SpacesTestPreparedPagesTest),
    pub delete: unsafe fn(*mut SpacesTestPreparedPagesTest),
    pub set_up: unsafe fn(*mut SpacesTestPreparedPagesTest),
    pub tear_down: unsafe fn(*mut SpacesTestPreparedPagesTest),
    pub test_body: unsafe fn(*mut SpacesTestPreparedPagesTest),
    pub setup: unsafe fn(*mut SpacesTestPreparedPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SPACES_TEST_PREPARED_PAGES_TEST_VTABLE: rt::Const<(rt::VTable<SpacesTestPreparedPagesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SpacesTestPreparedPagesTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest, base: TestWithHeapInternals);

impl SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    pub unsafe fn test_body(&self) {
        // --stress-concurrent-allocation is re-checked by the heap's allocation
        // observer on every step, so disabling it on the already created isolate is
        // sufficient for simulate_full_space.
        rt::object!(
            scope_stress_concurrent_allocation =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false)
        );
        TestWithHeapInternals::simulate_full_space(self.heap().old_space().cast());
        self.invoke_memory_reducing_major_gcs();
        // The pooled chunk count is IsolateGroup-wide, so this relies on the fixture
        // isolate being the only isolate in the group.
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.heap().memory_allocator_mut().get_pooled_chunks_count()),
            u32,
            usize,
            c"0u",
            c"heap()->memory_allocator()->GetPooledChunksCount()",
            c"../../test/unittests/heap/spaces-unittest.cc",
            1671
        );
    }
}

pub static SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_spaces_test_eager_discarding_in_collect_all_available_garbage_test_test_info() {
    *SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SpacesTest".p(), rt::zeroed!(allocator<i8>))).0), c"EagerDiscardingInCollectAllAvailableGarbage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/spaces-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1662)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1662), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/spaces-unittest.cc".p(), 1662), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSpacesTestEagerDiscardingInCollectAllAvailableGarbageTest>(TestFactoryImpl::<SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest>::new_spaces_test_eager_discarding_in_collect_all_available_garbage_test())).0).release().cast())
    };
}

impl SpacesTestEagerDiscardingInCollectAllAvailableGarbageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SPACES_TEST_EAGER_DISCARDING_IN_COLLECT_ALL_AVAILABLE_GARBAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: SpacesTestEagerDiscardingInCollectAllAvailableGarbageTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
