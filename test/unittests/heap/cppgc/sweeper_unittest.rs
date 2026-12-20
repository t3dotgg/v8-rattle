// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/sweeper-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcher128_2,
    MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed,
    MakeGarbageCollectedTraitInternalAllocationDispatcher240, MakeGarbageCollectedTraitInternalAllocationDispatcher256,
    MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2,
    MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_3,
    MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, make_garbage_collected,
    make_garbage_collected_allocation_handle_5, make_garbage_collected_ref,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::{HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::persistent::{BasicPersistent240, BasicPersistent256};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::PageAllocatorVtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrHeap, UniquePtrSweeperTestAllocationDuringFinalizationIsNotSweptTest,
    UniquePtrSweeperTestCoalesceFreeListEntriesTest,
    UniquePtrSweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    UniquePtrSweeperTestDiscardingNormalPageMemoryTest, UniquePtrSweeperTestDontSweepMarkedLargeObjectTest,
    UniquePtrSweeperTestDontSweepMarkedNormalObjectTest, UniquePtrSweeperTestLazySweepingDuringAllocationTest,
    UniquePtrSweeperTestLazySweepingNormalPagesTest, UniquePtrSweeperTestSweepDoesNotTriggerRecursiveGCTest,
    UniquePtrSweeperTestSweepMultipleObjectsOnPageTest, UniquePtrSweeperTestSweepMultiplePagesInSingleSpaceTest,
    UniquePtrSweeperTestSweepObjectsOnAllArenasTest, UniquePtrSweeperTestSweepOnAllocationTakeLastFreeListEntryTest,
    UniquePtrSweeperTestSweepUnmarkedLargeObjectTest, UniquePtrSweeperTestSweepUnmarkedNormalObjectTest,
    UniquePtrSweeperTestUnmarkObjectsTest,
    UniquePtrSweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest, allocator, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorGCedBasicPersistentAllocator240;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::inspector::v8_inspector_impl;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_allocating_finalizer;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_102_VALUE, SOURCE_LOCATION_IMPL_127_VALUE, SOURCE_LOCATION_IMPL_305_VALUE,
    SOURCE_LOCATION_IMPL_334_VALUE, SOURCE_LOCATION_IMPL_505_VALUE, SOURCE_LOCATION_IMPL_539_VALUE,
    SOURCE_LOCATION_IMPL_611_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_usize_usize, cmp_helper_lt_usize_u32, cmp_helper_ne_u8_mutrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_sweeper_test;
use crate::test_::unittests::heap::cppgc::allocation_unittest::Construct;
use crate::test_::unittests::heap::cppgc::test_platform::{DisableBackgroundTasksScope, TestPlatform};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr,
    cmp_helper_ne_ptr___wrap_iter, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const SIZE: usize> {
    pub vptr: *const rt::Table,
    pub array: [i8; SIZE],
}

impl GCed<128> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_128_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_128_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<131072> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_131072_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_131072_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<1> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_1_VTABLE.0.0.slots as *const rt::Table, array: [0; 1] }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_1_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<240> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_240_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_240_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<256> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_256_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_256_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_32_VTABLE.0.0.slots as *const rt::Table, array: [0; 32] }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_32_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<64> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_64_VTABLE.0.0.slots as *const rt::Table, array: [0; 64] }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_64_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl GCed<8> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const G_CED_8_VTABLE.0.0.slots as *const rt::Table, array: [0; 8] }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const G_CED_8_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

impl Construct for GCed<128> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCed::<128>::construct(this) }
}

impl Construct for GCed<131072> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCed::<131072>::construct(this) }
}

impl New for GCed<1> {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::<1>::new() }
}

impl Construct for GCed<240> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCed::<240>::construct(this) }
}

impl Construct for GCed<256> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCed::<256>::construct(this) }
}

impl New for GCed<32> {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::<32>::new() }
}

impl New for GCed<64> {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::<64>::new() }
}

impl New for GCed<8> {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::<8>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_2<const SIZE: usize> {
    pub destroy: unsafe fn(*mut GCed<SIZE>),
    pub delete: unsafe fn(*mut GCed<SIZE>),
    pub trace: unsafe fn(*const GCed<SIZE>, *mut Visitor),
}

pub static G_CED_128_VTABLE: rt::Const<(rt::VTable<GCed_2<128>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<128> {
        destroy: GCed::<128>::destroy,
        delete: |p0| unsafe {
            GCed::<128>::destroy(p0);
            GarbageCollected::<GCed<128>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<128>::trace,
    },
},));

pub static G_CED_131072_VTABLE: rt::Const<(rt::VTable<GCed_2<131072>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<131072> {
        destroy: GCed::<131072>::destroy,
        delete: |p0| unsafe {
            GCed::<131072>::destroy(p0);
            GarbageCollected::<GCed<131072>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<131072>::trace,
    },
},));

pub static G_CED_1_VTABLE: rt::Const<(rt::VTable<GCed_2<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<1> {
        destroy: GCed::<1>::destroy,
        delete: |p0| unsafe {
            GCed::<1>::destroy(p0);
            GarbageCollected::<GCed<1>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<1>::trace,
    },
},));

pub static G_CED_240_VTABLE: rt::Const<(rt::VTable<GCed_2<240>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<240> {
        destroy: GCed::<240>::destroy,
        delete: |p0| unsafe {
            GCed::<240>::destroy(p0);
            GarbageCollected::<GCed<240>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<240>::trace,
    },
},));

pub static G_CED_256_VTABLE: rt::Const<(rt::VTable<GCed_2<256>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<256> {
        destroy: GCed::<256>::destroy,
        delete: |p0| unsafe {
            GCed::<256>::destroy(p0);
            GarbageCollected::<GCed<256>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<256>::trace,
    },
},));

pub static G_CED_32_VTABLE: rt::Const<(rt::VTable<GCed_2<32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<32> {
        destroy: GCed::<32>::destroy,
        delete: |p0| unsafe {
            GCed::<32>::destroy(p0);
            GarbageCollected::<GCed<32>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<32>::trace,
    },
},));

pub static G_CED_64_VTABLE: rt::Const<(rt::VTable<GCed_2<64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<64> {
        destroy: GCed::<64>::destroy,
        delete: |p0| unsafe {
            GCed::<64>::destroy(p0);
            GarbageCollected::<GCed<64>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<64>::trace,
    },
},));

pub static G_CED_8_VTABLE: rt::Const<(rt::VTable<GCed_2<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_2::<8> {
        destroy: GCed::<8>::destroy,
        delete: |p0| unsafe {
            GCed::<8>::destroy(p0);
            GarbageCollected::<GCed<8>>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: GCed::<8>::trace,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTest {
    pub base: TestWithHeap,
}

impl SweeperTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const SWEEPER_TEST_VTABLE.0.0.slots as *const rt::Table;
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
    }

    #[inline]
    pub unsafe fn sweep(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        TestWithHeap::reset_linear_allocation_buffers(this as *mut TestWithHeap);
        let sweeper = HeapBase::sweeper(heap as *mut HeapBase);
        // Pretend do finish marking as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::notify_marking_started(
            HeapBase::stats_collector(heap as *mut HeapBase),
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(HeapBase::stats_collector(heap as *mut HeapBase), 0);
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::Atomic,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        Sweeper::start(sweeper, sweeping_config);
        Sweeper::finish_if_running(sweeper);
    }

    #[inline]
    pub unsafe fn mark_object(this: *mut Self, payload: *mut rt::c_void) {
        let header = HeapObjectHeader::from_object(payload);
        HeapObjectHeader::try_mark_atomic(header);
        let page = BasePage::from_payload(header as *mut rt::c_void);
        BasePage::increment_marked_bytes(
            page,
            if BasePage::is_large(page) {
                LargePage::payload_size(LargePage::from(page))
            } else {
                HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header)
            },
        );
    }

    #[inline]
    pub unsafe fn get_backend(this: *mut Self) -> *mut PageBackend {
        HeapBase::page_backend(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestVtable {
    pub destroy: unsafe fn(*mut SweeperTest),
    pub delete: unsafe fn(*mut SweeperTest),
    pub set_up: unsafe fn(*mut SweeperTest),
    pub tear_down: unsafe fn(*mut SweeperTest),
    pub test_body: unsafe fn(*mut SweeperTest),
    pub setup: unsafe fn(*mut SweeperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_VTABLE: rt::Const<(rt::VTable<SweeperTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestVtable {
        destroy: SweeperTest::destroy,
        delete: |p0| unsafe {
            SweeperTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedNormalObjectTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepUnmarkedNormalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepUnmarkedNormalObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepUnmarkedNormalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrSweeperTestSweepUnmarkedNormalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepUnmarkedNormalObjectTest>>(TestFactoryImplVtable::<SweeperTestSweepUnmarkedNormalObjectTest>::new_sweeper_test_sweep_unmarked_normal_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepUnmarkedNormalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_UNMARKED_NORMAL_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedNormalObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub delete: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest),
    pub setup: unsafe fn(*mut SweeperTestSweepUnmarkedNormalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_NORMAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepUnmarkedNormalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepUnmarkedNormalObjectTestVtable {
        destroy: SweeperTestSweepUnmarkedNormalObjectTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepUnmarkedNormalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepUnmarkedNormalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedNormalObjectTest {
    pub base: SweeperTest,
}

impl SweeperTestDontSweepMarkedNormalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        SweeperTest::mark_object(this as *mut SweeperTest, object as *mut rt::c_void);
        let page = BasePage::from_payload(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that page is returned back to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr___wrap_iter::<*mut *mut BasePage>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u8_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::lookup(SweeperTest::get_backend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_dont_sweep_marked_normal_object_test_test_info() {
    *SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestDontSweepMarkedNormalObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontSweepMarkedNormalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrSweeperTestDontSweepMarkedNormalObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestDontSweepMarkedNormalObjectTest>>(TestFactoryImplVtable::<SweeperTestDontSweepMarkedNormalObjectTest>::new_sweeper_test_dont_sweep_marked_normal_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestDontSweepMarkedNormalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedNormalObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub delete: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest),
    pub setup: unsafe fn(*mut SweeperTestDontSweepMarkedNormalObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_NORMAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDontSweepMarkedNormalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestDontSweepMarkedNormalObjectTestVtable {
        destroy: SweeperTestDontSweepMarkedNormalObjectTest::destroy,
        delete: |p0| unsafe {
            SweeperTestDontSweepMarkedNormalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestDontSweepMarkedNormalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedLargeObjectTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepUnmarkedLargeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let page = BasePage::from_payload(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that page is gone.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<__wrap_iter<*mut *mut BasePage>, __wrap_iter<*mut *mut BasePage>>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid_u8(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                PageBackend::lookup(SweeperTest::get_backend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_unmarked_large_object_test_test_info() {
    *SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepUnmarkedLargeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepUnmarkedLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrSweeperTestSweepUnmarkedLargeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepUnmarkedLargeObjectTest>>(TestFactoryImplVtable::<SweeperTestSweepUnmarkedLargeObjectTest>::new_sweeper_test_sweep_unmarked_large_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepUnmarkedLargeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepUnmarkedLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub delete: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest),
    pub setup: unsafe fn(*mut SweeperTestSweepUnmarkedLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_UNMARKED_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepUnmarkedLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepUnmarkedLargeObjectTestVtable {
        destroy: SweeperTestSweepUnmarkedLargeObjectTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepUnmarkedLargeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepUnmarkedLargeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedLargeObjectTest {
    pub base: SweeperTest,
}

impl SweeperTestDontSweepMarkedLargeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        SweeperTest::mark_object(this as *mut SweeperTest, object as *mut rt::c_void);
        let page = BasePage::from_payload(object as *mut rt::c_void);
        let space = BasePage::space(page);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that page is returned back to the space.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr___wrap_iter::<*mut *mut BasePage>(
                &raw mut gtest_ar,
                c"space.end()".as_ptr(),
                c"std::find(space.begin(), space.end(), page)".as_ptr(),
                &BaseSpace::end(space),
                &find_ptr___wrap_iter_2::<*mut *mut BasePage, *mut BasePage, *mut BasePage>(
                    BaseSpace::begin(space),
                    BaseSpace::end(space),
                    &raw const page,
                ),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u8_mutrtcvoid(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"GetBackend()->Lookup(reinterpret_cast<Address>(object))".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &PageBackend::lookup(SweeperTest::get_backend(this as *mut SweeperTest), object as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_dont_sweep_marked_large_object_test_test_info() {
    *SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestDontSweepMarkedLargeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontSweepMarkedLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrSweeperTestDontSweepMarkedLargeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestDontSweepMarkedLargeObjectTest>>(TestFactoryImplVtable::<SweeperTestDontSweepMarkedLargeObjectTest>::new_sweeper_test_dont_sweep_marked_large_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestDontSweepMarkedLargeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDontSweepMarkedLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub delete: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub set_up: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub tear_down: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub test_body: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest),
    pub setup: unsafe fn(*mut SweeperTestDontSweepMarkedLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DONT_SWEEP_MARKED_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDontSweepMarkedLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestDontSweepMarkedLargeObjectTestVtable {
        destroy: SweeperTestDontSweepMarkedLargeObjectTest::destroy,
        delete: |p0| unsafe {
            SweeperTestDontSweepMarkedLargeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestDontSweepMarkedLargeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultipleObjectsOnPageTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepMultipleObjectsOnPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let number_of_objects: usize = 5373;
        for _ in 0..number_of_objects {
            make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kNumberOfObjects".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &raw const number_of_objects,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_multiple_objects_on_page_test_test_info() {
    *SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepMultipleObjectsOnPageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepMultipleObjectsOnPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrSweeperTestSweepMultipleObjectsOnPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepMultipleObjectsOnPageTest>>(TestFactoryImplVtable::<SweeperTestSweepMultipleObjectsOnPageTest>::new_sweeper_test_sweep_multiple_objects_on_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepMultipleObjectsOnPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultipleObjectsOnPageTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub delete: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest),
    pub setup: unsafe fn(*mut SweeperTestSweepMultipleObjectsOnPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_OBJECTS_ON_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepMultipleObjectsOnPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepMultipleObjectsOnPageTestVtable {
        destroy: SweeperTestSweepMultipleObjectsOnPageTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepMultipleObjectsOnPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepMultipleObjectsOnPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepObjectsOnAllArenasTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepObjectsOnAllArenasTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        make_garbage_collected::<GCed<64>, MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed_3, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        make_garbage_collected_allocation_handle_5::<
            GCed<128>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher128_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &5,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_objects_on_all_arenas_test_test_info() {
    *SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepObjectsOnAllArenasTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepObjectsOnAllArenas".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrSweeperTestSweepObjectsOnAllArenasTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepObjectsOnAllArenasTest>>(TestFactoryImplVtable::<SweeperTestSweepObjectsOnAllArenasTest>::new_sweeper_test_sweep_objects_on_all_arenas_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepObjectsOnAllArenasTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepObjectsOnAllArenasTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub delete: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest),
    pub setup: unsafe fn(*mut SweeperTestSweepObjectsOnAllArenasTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_OBJECTS_ON_ALL_ARENAS_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepObjectsOnAllArenasTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepObjectsOnAllArenasTestVtable {
        destroy: SweeperTestSweepObjectsOnAllArenasTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepObjectsOnAllArenasTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepObjectsOnAllArenasTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultiplePagesInSingleSpaceTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepMultiplePagesInSingleSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &3,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_multiple_pages_in_single_space_test_test_info() {
    *SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepMultiplePagesInSingleSpaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepMultiplePagesInSingleSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrSweeperTestSweepMultiplePagesInSingleSpaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepMultiplePagesInSingleSpaceTest>>(TestFactoryImplVtable::<SweeperTestSweepMultiplePagesInSingleSpaceTest>::new_sweeper_test_sweep_multiple_pages_in_single_space_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepMultiplePagesInSingleSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepMultiplePagesInSingleSpaceTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub delete: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest),
    pub setup: unsafe fn(*mut SweeperTestSweepMultiplePagesInSingleSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_MULTIPLE_PAGES_IN_SINGLE_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepMultiplePagesInSingleSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepMultiplePagesInSingleSpaceTestVtable {
        destroy: SweeperTestSweepMultiplePagesInSingleSpaceTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepMultiplePagesInSingleSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepMultiplePagesInSingleSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCoalesceFreeListEntriesTest {
    pub base: SweeperTest,
}

impl SweeperTestCoalesceFreeListEntriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object1 =
            make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let object2 =
            make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let object3 =
            make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let object4 =
            make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        SweeperTest::mark_object(this as *mut SweeperTest, object1 as *mut rt::c_void);
        SweeperTest::mark_object(this as *mut SweeperTest, object4 as *mut rt::c_void);
        let object2_start = HeapObjectHeader::from_object(object2 as *mut rt::c_void) as *mut u8;
        let object3_end = (HeapObjectHeader::from_object(object3 as *mut rt::c_void) as *mut u8).add(
            HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                object3 as *mut rt::c_void,
            )),
        );
        let page = BasePage::from_payload(object2 as *mut rt::c_void) as *const BasePage;
        let freelist = NormalPageSpace::free_list(NormalPageSpace::from(BasePage::space(page))) as *const FreeList;
        let coalesced_block = FreeListBlock {
            address: object2_start as *mut rt::c_void,
            size: rt::ptr_diff(object3_end, object2_start) as usize,
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        freelist,
                        coalesced_block
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"freelist.ContainsForTesting(coalesced_block)".as_ptr(),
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
        SweeperTest::sweep(this as *mut SweeperTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(FreeList::contains_for_testing(
                        freelist,
                        coalesced_block
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"freelist.ContainsForTesting(coalesced_block)".as_ptr(),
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
    }
}

pub static SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_coalesce_free_list_entries_test_test_info() {
    *SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestCoalesceFreeListEntriesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CoalesceFreeListEntries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrSweeperTestCoalesceFreeListEntriesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestCoalesceFreeListEntriesTest>>(TestFactoryImplVtable::<SweeperTestCoalesceFreeListEntriesTest>::new_sweeper_test_coalesce_free_list_entries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestCoalesceFreeListEntriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCoalesceFreeListEntriesTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub delete: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub set_up: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub tear_down: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub test_body: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest),
    pub setup: unsafe fn(*mut SweeperTestCoalesceFreeListEntriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_COALESCE_FREE_LIST_ENTRIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestCoalesceFreeListEntriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestCoalesceFreeListEntriesTestVtable {
        destroy: SweeperTestCoalesceFreeListEntriesTest::destroy,
        delete: |p0| unsafe {
            SweeperTestCoalesceFreeListEntriesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestCoalesceFreeListEntriesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInDestructor {
    pub heap: *mut Heap,
}

impl GCInDestructor {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Instead of directly calling GC, allocations should be supported here as
        // well.
        Heap::collect_garbage((*this).heap, GCConfig::conservative_atomic_config());
    }
}

impl v8_inspector_impl::New<*mut Heap> for GCInDestructor {
    #[inline(always)]
    unsafe fn new(heap: *mut Heap) -> Self { GCInDestructor::new(heap) }
}

impl Destroy for GCInDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCInDestructor::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut internal_heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        let saved_epoch = Heap::epoch(internal_heap);
        make_garbage_collected_ref::<*mut Heap, GCInDestructor>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut internal_heap,
        );
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"saved_epoch + 1".as_ptr(),
                c"internal_heap->epoch()".as_ptr(),
                &saved_epoch.wrapping_add(1),
                &Heap::epoch(internal_heap),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_does_not_trigger_recursive_gc_test_test_info() {
    *SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepDoesNotTriggerRecursiveGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepDoesNotTriggerRecursiveGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrSweeperTestSweepDoesNotTriggerRecursiveGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepDoesNotTriggerRecursiveGCTest>>(TestFactoryImplVtable::<SweeperTestSweepDoesNotTriggerRecursiveGCTest>::new_sweeper_test_sweep_does_not_trigger_recursive_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestSweepDoesNotTriggerRecursiveGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub delete: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest),
    pub setup: unsafe fn(*mut SweeperTestSweepDoesNotTriggerRecursiveGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_DOES_NOT_TRIGGER_RECURSIVE_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepDoesNotTriggerRecursiveGCTestVtable {
        destroy: SweeperTestSweepDoesNotTriggerRecursiveGCTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepDoesNotTriggerRecursiveGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepDoesNotTriggerRecursiveGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestUnmarkObjectsTest {
    pub base: SweeperTest,
}

impl SweeperTestUnmarkObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let normal_object =
            make_garbage_collected::<GCed<32>, MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed_2, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
        let large_object = make_garbage_collected_allocation_handle_5::<
            GCed<131072>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed_2,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let normal_object_header = HeapObjectHeader::from_object(normal_object as *mut rt::c_void);
        let large_object_header = HeapObjectHeader::from_object(large_object as *mut rt::c_void);
        SweeperTest::mark_object(this as *mut SweeperTest, normal_object as *mut rt::c_void);
        SweeperTest::mark_object(this as *mut SweeperTest, large_object as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(normal_object_header)),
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        263,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"normal_object_header.IsMarked()".as_ptr(),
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
        expect_true_2!(
            HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(large_object_header),
            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc",
            c"large_object_header.IsMarked()"
        );
        SweeperTest::sweep(this as *mut SweeperTest);
        if HeapBase::generational_gc_supported(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
        ) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(normal_object_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            269,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"normal_object_header.IsMarked()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(large_object_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            270,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"large_object_header.IsMarked()".as_ptr(),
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
        } else {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(normal_object_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            272,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"normal_object_header.IsMarked()".as_ptr(),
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
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(large_object_header)),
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
                                __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                                __size: 51,
                                _of: std::marker::PhantomData,
                            },
                            273,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"large_object_header.IsMarked()".as_ptr(),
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
    }
}

pub static SWEEPER_TEST_UNMARK_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_unmark_objects_test_test_info() {
    *SWEEPER_TEST_UNMARK_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestUnmarkObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnmarkObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                251,
            ),
            UniquePtrSweeperTestUnmarkObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestUnmarkObjectsTest>>(
                    TestFactoryImplVtable::<SweeperTestUnmarkObjectsTest>::new_sweeper_test_unmark_objects_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestUnmarkObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_UNMARK_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestUnmarkObjectsTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub delete: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub set_up: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub tear_down: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub test_body: unsafe fn(*mut SweeperTestUnmarkObjectsTest),
    pub setup: unsafe fn(*mut SweeperTestUnmarkObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_UNMARK_OBJECTS_TEST_VTABLE: rt::Const<(rt::VTable<SweeperTestUnmarkObjectsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SweeperTestUnmarkObjectsTestVtable {
            destroy: SweeperTestUnmarkObjectsTest::destroy,
            delete: |p0| unsafe {
                SweeperTestUnmarkObjectsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SweeperTestUnmarkObjectsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingDuringAllocationTest {
    pub base: SweeperTest,
}

impl SweeperTestLazySweepingDuringAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The test allocates objects in such a way that the object with its header is
        // power of two. This is to make sure that if there is some padding at the end
        // of the page, it will go to a different freelist bucket. To get that,
        // subtract vptr and object-header-size from a power-of-two.
        // This test expects each page contain at least 2 objects.
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        rt::scoped!(VectorGCedBasicPersistentAllocator240, first_page = VectorGCedBasicPersistentAllocator240::new());
        {
            rt::temp!(t, BasicPersistent240);
            BasicPersistent240::construct_240(
                t.p(),
                make_garbage_collected_allocation_handle_5::<
                    GCed<240>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher240,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_611_VALUE.p() }),
            );
            VectorGCedBasicPersistentAllocator240::push_back_move_basic_persistent_move(&raw mut first_page, t.live());
        }
        let expected_address_on_first_page =
            make_garbage_collected_allocation_handle_5::<
                GCed<240>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher240,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        for _ in 2..OBJECTS_PER_PAGE {
            {
                rt::temp!(t, BasicPersistent240);
                BasicPersistent240::construct_240(
                    t.p(),
                    make_garbage_collected_allocation_handle_5::<
                        GCed<240>,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher240,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
                );
                VectorGCedBasicPersistentAllocator240::push_back_move_basic_persistent_move(
                    &raw mut first_page,
                    t.live(),
                );
            }
        }
        rt::scoped!(VectorGCedBasicPersistentAllocator240, second_page = VectorGCedBasicPersistentAllocator240::new());
        {
            rt::temp!(t, BasicPersistent240);
            BasicPersistent240::construct_240(
                t.p(),
                make_garbage_collected_allocation_handle_5::<
                    GCed<240>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher240,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
            );
            VectorGCedBasicPersistentAllocator240::push_back_move_basic_persistent_move(&raw mut second_page, t.live());
        }
        let expected_address_on_second_page =
            make_garbage_collected_allocation_handle_5::<
                GCed<240>,
                MakeGarbageCollectedTraitInternalAllocationDispatcher240,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        for _ in 2..OBJECTS_PER_PAGE {
            {
                rt::temp!(t, BasicPersistent240);
                BasicPersistent240::construct_240(
                    t.p(),
                    make_garbage_collected_allocation_handle_5::<
                        GCed<240>,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher240,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_539_VALUE.p() }),
                );
                VectorGCedBasicPersistentAllocator240::push_back_move_basic_persistent_move(
                    &raw mut second_page,
                    t.live(),
                );
            }
        }
        rt::object!(
            no_concurrent_sweep_scope = DisableBackgroundTasksScope::construct(
                rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get()
            )
        );
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
        Heap::collect_garbage(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)), TEST_BODY_CONFIG);
        // Incremental sweeping is active and the space should have two pages with
        // no room for an additional GCedObject. Allocating a new GCedObject should
        // trigger sweeping. All objects other than the 2nd object on each page are
        // marked. Lazy sweeping on allocation should reclaim the object on one of
        // the pages and reuse its memory. The object on the other page should remain
        // un-reclaimed. To confirm: the newly object will be allcoated at one of the
        // expected addresses and the GCedObject destructor is only called once.
        let new_object1 = make_garbage_collected_allocation_handle_5::<
            GCed<240>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher240,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        new_object1 == expected_address_on_first_page || new_object1 == expected_address_on_second_page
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"(new_object1 == expected_address_on_first_page) || (new_object1 == expected_address_on_second_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Allocating again should reclaim the other unmarked object and reuse its
        // memory. The destructor will be called again and the new object will be
        // allocated in one of the expected addresses but not the same one as before.
        let new_object2 = make_garbage_collected_allocation_handle_5::<
            GCed<240>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher240,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        new_object2 == expected_address_on_first_page || new_object2 == expected_address_on_second_page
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        338,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"(new_object2 == expected_address_on_first_page) || (new_object2 == expected_address_on_second_page)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<GCed<240>>(
                &raw mut gtest_ar,
                c"new_object1".as_ptr(),
                c"new_object2".as_ptr(),
                &raw const new_object1,
                &raw const new_object2,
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_lazy_sweeping_during_allocation_test_test_info() {
    *SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestLazySweepingDuringAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LazySweepingDuringAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                277,
            ),
            UniquePtrSweeperTestLazySweepingDuringAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestLazySweepingDuringAllocationTest>>(TestFactoryImplVtable::<SweeperTestLazySweepingDuringAllocationTest>::new_sweeper_test_lazy_sweeping_during_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const OBJECTS_PER_PAGE: usize = 503;

pub const TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestLazySweepingDuringAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingDuringAllocationTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub delete: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub set_up: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub tear_down: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub test_body: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest),
    pub setup: unsafe fn(*mut SweeperTestLazySweepingDuringAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_LAZY_SWEEPING_DURING_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestLazySweepingDuringAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestLazySweepingDuringAllocationTestVtable {
        destroy: SweeperTestLazySweepingDuringAllocationTest::destroy,
        delete: |p0| unsafe {
            SweeperTestLazySweepingDuringAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestLazySweepingDuringAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingNormalPagesTest {
    pub base: SweeperTest,
}

impl SweeperTestLazySweepingNormalPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        346,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_BODY_CONFIG,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &2,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_lazy_sweeping_normal_pages_test_test_info() {
    *SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestLazySweepingNormalPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LazySweepingNormalPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    342,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                342,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                342,
            ),
            UniquePtrSweeperTestLazySweepingNormalPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestLazySweepingNormalPagesTest>>(TestFactoryImplVtable::<SweeperTestLazySweepingNormalPagesTest>::new_sweeper_test_lazy_sweeping_normal_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::Incremental,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestLazySweepingNormalPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestLazySweepingNormalPagesTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub delete: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub set_up: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub tear_down: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub test_body: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest),
    pub setup: unsafe fn(*mut SweeperTestLazySweepingNormalPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_LAZY_SWEEPING_NORMAL_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestLazySweepingNormalPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestLazySweepingNormalPagesTestVtable {
        destroy: SweeperTestLazySweepingNormalPagesTest::destroy,
        delete: |p0| unsafe {
            SweeperTestLazySweepingNormalPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestLazySweepingNormalPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatingFinalizer {
    pub allocation_handle: *mut AllocationHandle,
}

impl AllocatingFinalizer {
    #[inline]
    pub unsafe fn new(allocation_handle: *mut AllocationHandle) -> Self { Self { allocation_handle } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        make_garbage_collected::<GCed<8>, MakeGarbageCollectedTraitInternalAllocationDispatcher8_2, 0>(
            (*this).allocation_handle,
        );
        *DESTRUCTOR_CALLCOUNT.p() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Destroy for AllocatingFinalizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AllocatingFinalizer::destroy(this) }
}

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    pub base: SweeperTest,
}

impl SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    pub unsafe fn test_body(this: *mut Self) {
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
        make_garbage_collected_allocating_finalizer(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"AllocatingFinalizer::destructor_callcount_".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_allocation_during_finalization_is_not_swept_test_test_info() {
    *SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestAllocationDuringFinalizationIsNotSweptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocationDuringFinalizationIsNotSwept".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrSweeperTestAllocationDuringFinalizationIsNotSweptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestAllocationDuringFinalizationIsNotSweptTest>>(TestFactoryImplVtable::<SweeperTestAllocationDuringFinalizationIsNotSweptTest>::new_sweeper_test_allocation_during_finalization_is_not_swept_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestAllocationDuringFinalizationIsNotSweptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub delete: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub set_up: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub tear_down: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub test_body: unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest),
    pub setup:
        unsafe fn(*mut SweeperTestAllocationDuringFinalizationIsNotSweptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_ALLOCATION_DURING_FINALIZATION_IS_NOT_SWEPT_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestAllocationDuringFinalizationIsNotSweptTestVtable {
        destroy: SweeperTestAllocationDuringFinalizationIsNotSweptTest::destroy,
        delete: |p0| unsafe {
            SweeperTestAllocationDuringFinalizationIsNotSweptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestAllocationDuringFinalizationIsNotSweptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDiscardingNormalPageMemoryTest {
    pub base: SweeperTest,
}

impl SweeperTestDiscardingNormalPageMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        // Test ensures that free list payload is discarded and accounted for on page
        // level.
        let holder = make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        TestWithHeap::conservative_memory_discarding_gc(&raw mut (*this).base.base);
        let page = BasePage::from_payload(holder as *mut rt::c_void);
        // Assume the `holder` object is the first on the page for simplifying exact
        // discarded count.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_ptr::<GCed<1>>(
                &raw mut gtest_ar,
                c"static_cast<void*>(page->PayloadStart() + sizeof(HeapObjectHeader))".as_ptr(),
                c"holder".as_ptr(),
                &(BasePage::payload_start(page).add(size_of::<HeapObjectHeader>()) as *mut rt::c_void),
                &raw const holder,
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        402,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // No other object on the page is live.
        let free_list_payload_start = BasePage::payload_start(page)
            .add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                holder as *mut rt::c_void,
            )))
            .add(size_of::<usize>());
        let object = TestWithPlatform::get_platform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        let object_2 = DefaultPlatform::get_page_allocator(object);
        let start = round_up_usize(
            free_list_payload_start as usize,
            ((**(object_2 as *const *const PageAllocatorVtable)).commit_page_size)(object_2) as isize,
        );
        let end = round_down_usize(BasePage::payload_end(page) as usize, {
            let object_3 = TestWithPlatform::get_platform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
            let object_4 = DefaultPlatform::get_page_allocator(object_3);
            ((**(object_4 as *const *const PageAllocatorVtable)).commit_page_size)(object_4)
        } as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_usize(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"start".as_ptr(),
                &raw const end,
                &raw const start,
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"page->discarded_memory()".as_ptr(),
                c"end - start".as_ptr(),
                &BasePage::discarded_memory(page),
                &end.wrapping_sub(start),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_discarding_normal_page_memory_test_test_info() {
    *SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestDiscardingNormalPageMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiscardingNormalPageMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrSweeperTestDiscardingNormalPageMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestDiscardingNormalPageMemoryTest>>(TestFactoryImplVtable::<SweeperTestDiscardingNormalPageMemoryTest>::new_sweeper_test_discarding_normal_page_memory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestDiscardingNormalPageMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestDiscardingNormalPageMemoryTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub delete: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub set_up: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub tear_down: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub test_body: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest),
    pub setup: unsafe fn(*mut SweeperTestDiscardingNormalPageMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_DISCARDING_NORMAL_PAGE_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestDiscardingNormalPageMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestDiscardingNormalPageMemoryTestVtable {
        destroy: SweeperTestDiscardingNormalPageMemoryTest::destroy,
        delete: |p0| unsafe {
            SweeperTestDiscardingNormalPageMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestDiscardingNormalPageMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub ref_: BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    pub weak_ref: BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            ref_: BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::new(SourceLocation::current(
                source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE.p() },
            )),
            weak_ref: BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::new(SourceLocation::current(
                source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE.p() },
            )),
        }
    }
}

impl New for Holder {
    #[inline(always)]
    unsafe fn new() -> Self { Holder::new() }
}

impl Holder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy>(
                        &raw mut (*this).ref_
                    ),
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        427,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy>(
                        &raw mut (*this).weak_ref
                    ),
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
                            __data: c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_ref".as_ptr(),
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
        *HOLDER_DESTRUCTOR_CALLCOUNT.p() = (*HOLDER_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
        BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::destroy(&raw mut (*this).weak_ref);
        BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::destroy(&raw mut (*this).ref_);
    }
}

impl Destroy for Holder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Holder::destroy(this) }
}

pub static HOLDER_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub base: SweeperTest,
}

impl SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        *HOLDER_DESTRUCTOR_CALLCOUNT.p() = 0;
        let holder = make_garbage_collected::<
            Holder,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Holder, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::scoped!(
            UniquePtrHeap,
            remote_heap = {
                rt::temp!(t, shared_ptr<TestPlatform>);
                rt::temp!(t_2, HeapOptions);
                *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base);
                heap::Heap::create(<shared_ptr<Platform>>::from_shared_ptr_move_test_platform(t.live()), {
                    HeapOptions::default(t_2.p());
                    t_2.live()
                })
            }
        );
        // The case below must be able to clear both, the CTP and WCTP.
        BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::assign_ptr(
            &raw mut (*holder).ref_,
            make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(
                heap::Heap::get_allocation_handle(remote_heap.arrow()),
            ),
        );
        BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::assign_ptr(
            &raw mut (*holder).weak_ref,
            make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(
                heap::Heap::get_allocation_handle(remote_heap.arrow()),
            ),
        );
        rt::object!(
            no_concurrent_sweep_scope = DisableBackgroundTasksScope::construct(
                rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get()
            )
        );
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::NoHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // CrossThreadPersistent slot should be unpoisoned.

        // Terminate the remote heap which should also clear `holder->ref`. The slot
        // for `ref` should have been unpoisoned by the GC.
        HeapBase::terminate(Heap::from(remote_heap.get()) as *mut HeapBase);
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Sweeper::finish_if_running(HeapBase::sweeper(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Holder::destructor_callcount".as_ptr(),
                &1,
                HOLDER_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_cross_thread_persistent_can_be_cleared_from_other_thread_test_test_info() {
    *SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossThreadPersistentCanBeClearedFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    441,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                441,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                441,
            ),
            UniquePtrSweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest>>(TestFactoryImplVtable::<SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest>::new_sweeper_test_cross_thread_persistent_can_be_cleared_from_other_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub delete: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub set_up: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub tear_down: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub test_body: unsafe fn(*mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub setup: unsafe fn(
        *mut SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
        destroy: SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest::destroy,
        delete: |p0| unsafe {
            SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestCrossThreadPersistentCanBeClearedFromOtherThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub base: SweeperTest,
}

impl SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        *HOLDER_DESTRUCTOR_CALLCOUNT.p() = 0;
        let holder = make_garbage_collected::<
            Holder,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<Holder, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::scoped!(
            UniquePtrHeap,
            remote_heap = {
                rt::temp!(t, shared_ptr<TestPlatform>);
                rt::temp!(t_2, HeapOptions);
                *t.p() = TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base);
                heap::Heap::create(<shared_ptr<Platform>>::from_shared_ptr_move_test_platform(t.live()), {
                    HeapOptions::default(t_2.p());
                    t_2.live()
                })
            }
        );
        BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::assign_ptr(
            &raw mut (*holder).weak_ref,
            make_garbage_collected::<GCed<1>, MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed, 0>(
                heap::Heap::get_allocation_handle(remote_heap.arrow()),
            ),
        );
        rt::object!(
            no_concurrent_sweep_scope = DisableBackgroundTasksScope::construct(
                rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get()
            )
        );
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_BODY_CONFIG,
        );
        // `holder` is unreachable (as the stack is not scanned) and will be
        // reclaimed. Its payload memory is generally poisoned at this point. The
        // WeakCrossThreadPersistent slot should be unpoisoned during clearing.

        // GC in the remote heap should also clear `holder->weak_ref`. The slot for
        // `weak_ref` should be unpoisoned by the GC.
        Heap::collect_garbage(
            Heap::from(remote_heap.get()),
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::NoHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
        // Finish the sweeper which will find the CrossThreadPersistent in cleared
        // state.
        Sweeper::finish_if_running(HeapBase::sweeper(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Holder::destructor_callcount".as_ptr(),
                &1,
                HOLDER_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_sweeper_test_weak_cross_thread_persistent_can_be_cleared_from_other_thread_test_test_info() {
    *SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakCrossThreadPersistentCanBeClearedFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    472,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                472,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                472,
            ),
            UniquePtrSweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest>>(TestFactoryImplVtable::<SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest>::new_sweeper_test_weak_cross_thread_persistent_can_be_cleared_from_other_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_TEST_BODY_CONFIG: GCConfig =
    GCConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Atomic,
        sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
        free_memory_handling: FreeMemoryHandling::RetainMemory,
        is_forced_gc: IsForcedGC::NotForced,
    };

impl SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub delete: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub set_up: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub tear_down: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub test_body: unsafe fn(*mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest),
    pub setup: unsafe fn(
        *mut SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_WEAK_CROSS_THREAD_PERSISTENT_CAN_BE_CLEARED_FROM_OTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTestVtable {
        destroy: SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest::destroy,
        delete: |p0| unsafe {
            SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestWeakCrossThreadPersistentCanBeClearedFromOtherThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    pub base: SweeperTest,
}

impl SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The test allocates the following layout:
        // |--object-A--|-object-B-|--object-A--|---free-space---|
        // Objects A are reachable, whereas object B is not. sizeof(B) is smaller than
        // that of A. The test starts garbage-collection with lazy sweeping, then
        // tries to allocate object A, expecting the allocation to end up on the same
        // page at the free-space.
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        // Allocate the layout.
        rt::object!(
            a1 = BasicPersistent256::construct_256(
                make_garbage_collected_allocation_handle_5::<
                    GCed<256>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher256,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_505_VALUE.p() })
            )
        );
        make_garbage_collected_allocation_handle_5::<GCed<240>, MakeGarbageCollectedTraitInternalAllocationDispatcher240>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        rt::object!(
            a2 = BasicPersistent256::construct_256(
                make_garbage_collected_allocation_handle_5::<
                    GCed<256>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher256,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_305_VALUE.p() })
            )
        );
        let free_space_start: *const u8 = {
            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(
                &raw mut t,
                HeapObjectHeader::from_object(BasicPersistent256::get(a2) as *mut rt::c_void),
            );
            ObjectView::<{ AccessMode::NonAtomic as u8 }>::end(&raw mut t)
        };
        // Start the GC without sweeping.
        rt::object!(
            no_concurrent_sweep_scope = DisableBackgroundTasksScope::construct(
                rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get()
            )
        );
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_BODY_CONFIG,
        );
        // Allocate and sweep.
        let allocated_after_sweeping = make_garbage_collected_allocation_handle_5::<
            GCed<256>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher256,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))
            as *const GCed<256>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_str_str_2(
                &raw mut gtest_ar,
                c"free_space_start".as_ptr(),
                c"reinterpret_cast<ConstAddress>( &HeapObjectHeader::FromObject(allocated_after_sweeping))".as_ptr(),
                &raw const free_space_start,
                &(HeapObjectHeader::from_object_2(allocated_after_sweeping as *const rt::c_void) as *const u8),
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
                        c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_sweeper_test_sweep_on_allocation_take_last_free_list_entry_test_test_info() {
    *SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSweeperTestSweepOnAllocationTakeLastFreeListEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SweeperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SweepOnAllocationTakeLastFreeListEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            get_type_id_sweeper_test(),
            SuiteApiResolver::<SweeperTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<SweeperTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/sweeper-unittest.cc".as_ptr(),
                504,
            ),
            UniquePtrSweeperTestSweepOnAllocationTakeLastFreeListEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SweeperTestSweepOnAllocationTakeLastFreeListEntryTest>>(TestFactoryImplVtable::<SweeperTestSweepOnAllocationTakeLastFreeListEntryTest>::new_sweeper_test_sweep_on_allocation_take_last_free_list_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_TEST_BODY_CONFIG: GCConfig = GCConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
    free_memory_handling: FreeMemoryHandling::RetainMemory,
    is_forced_gc: IsForcedGC::NotForced,
};

impl SweeperTestSweepOnAllocationTakeLastFreeListEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SweeperTest::construct(this as *mut SweeperTest);
        *(this as *mut *const rt::Table) =
            &raw const SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SweeperTest::destroy(this as *mut SweeperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable {
    pub destroy: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub delete: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub set_up: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub tear_down: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub test_body: unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest),
    pub setup:
        unsafe fn(*mut SweeperTestSweepOnAllocationTakeLastFreeListEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWEEPER_TEST_SWEEP_ON_ALLOCATION_TAKE_LAST_FREE_LIST_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SweeperTestSweepOnAllocationTakeLastFreeListEntryTestVtable {
        destroy: SweeperTestSweepOnAllocationTakeLastFreeListEntryTest::destroy,
        delete: |p0| unsafe {
            SweeperTestSweepOnAllocationTakeLastFreeListEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SweeperTestSweepOnAllocationTakeLastFreeListEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
