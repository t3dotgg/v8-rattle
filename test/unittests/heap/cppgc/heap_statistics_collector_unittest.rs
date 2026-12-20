// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4,
    MakeGarbageCollectedTraitInternalAllocationDispatcher65536, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::heap_statistics::{DetailLevel, HeapStatistics};
use crate::include::cppgc::persistent::BasicPersistent1GCed;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest,
    UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest,
    UniquePtrHeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest,
    UniquePtrHeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest,
    UniquePtrHeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest,
    UniquePtrHeapStatisticsCollectorTestNonEmptyLargePageTest,
    UniquePtrHeapStatisticsCollectorTestNonEmptyNormalPageTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorPageStatistics, VectorSpaceStatistics};
use crate::src::heap::cppgc_internal::globals::{PAGE_SIZE_LOG2_STATIC, PAGE_SIZE_STATIC};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::raw_heap::NUMBER_OF_REGULAR_SPACES_STATIC;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::lib::source_location::{SOURCE_LOCATION_IMPL_173_VALUE, SOURCE_LOCATION_IMPL_29_VALUE};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_usize_usize, cmp_helper_ne_string, cmp_helper_ne_u32_3,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_statistics_collector_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest {
    pub base: TestWithHeap,
}

impl HeapStatisticsCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub setup: unsafe fn(*mut HeapStatisticsCollectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_VTABLE: rt::Const<(rt::VTable<HeapStatisticsCollectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapStatisticsCollectorTestVtable {
            destroy: HeapStatisticsCollectorTest::destroy,
            delete: |p0| unsafe {
                HeapStatisticsCollectorTest::destroy(p0);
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
pub struct HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            HeapStatistics,
            brief_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Brief
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DetailLevel, DetailLevel>(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kBrief".as_ptr(),
                c"brief_stats.detail_level".as_ptr(),
                &DetailLevel::Brief,
                &raw const (*brief_stats).detail_level,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        24,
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
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        25,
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
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        26,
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
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        27,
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
                    assertion_result: AssertionResult::from_bool(VectorSpaceStatistics::empty(
                        &raw const (*brief_stats).space_stats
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
                            __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"brief_stats.space_stats.empty()".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"EmptyHeapBriefStatisitcs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrHeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest>>(TestFactoryImplVtable::<HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest>::new_heap_statistics_collector_test_empty_heap_brief_statisitcs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_BRIEF_STATISITCS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest),
    pub setup:
        unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_BRIEF_STATISITCS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTestVtable {
        destroy: HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            HeapStatistics,
            detailed_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Detailed
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DetailLevel, DetailLevel>(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &DetailLevel::Detailed,
                &raw const (*detailed_stats).detail_level,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        35,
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
                c"detailed_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        36,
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
                c"detailed_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        37,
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
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            &VectorSpaceStatistics::size(&raw const (*detailed_stats).space_stats),
            c"RawHeap::kNumberOfRegularSpaces",
            c"detailed_stats.space_stats.size()",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
        );
        for space_stats in rt::each(
            VectorSpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i,
            VectorSpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    &0,
                    &raw const (*space_stats).used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            42,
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
                    c"space_stats.used_size_bytes".as_ptr(),
                    &0,
                    &raw const (*space_stats).used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            43,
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
                        assertion_result: AssertionResult::from_bool(VectorPageStatistics::empty(
                            &raw const (*space_stats).page_stats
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
                                __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size: 69,
                                _of: std::marker::PhantomData,
                            },
                            44,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"space_stats.page_stats.empty()".as_ptr(),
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
            if eq_str(&raw const (*space_stats).name, c"LargePageSpace".as_ptr()) {
                // Large page space has no free list.
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                VectorElementOfImplCorpusTypeAllocator::empty(
                                    &raw const (*space_stats).free_list_stats.bucket_size
                                )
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
                                    __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size: 69,
                                    _of: std::marker::PhantomData,
                                },
                                47,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.bucket_size.empty()".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                VectorElementOfImplCorpusTypeAllocator::empty(
                                    &raw const (*space_stats).free_list_stats.free_count
                                )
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
                                    __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size: 69,
                                    _of: std::marker::PhantomData,
                                },
                                48,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.free_count.empty()".as_ptr(),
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
                            assertion_result: AssertionResult::from_bool(
                                VectorElementOfImplCorpusTypeAllocator::empty(
                                    &raw const (*space_stats).free_list_stats.free_size
                                )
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
                                    __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size: 69,
                                    _of: std::marker::PhantomData,
                                },
                                49,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.free_size.empty()".as_ptr(),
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
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.bucket_size.size()".as_ptr(),
                        PAGE_SIZE_LOG2_STATIC.p(),
                        &VectorElementOfImplCorpusTypeAllocator::size(
                            &raw const (*space_stats).free_list_stats.bucket_size,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                51,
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
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.free_count.size()".as_ptr(),
                        PAGE_SIZE_LOG2_STATIC.p(),
                        &VectorElementOfImplCorpusTypeAllocator::size(
                            &raw const (*space_stats).free_list_stats.free_count,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                52,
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
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.free_size.size()".as_ptr(),
                        PAGE_SIZE_LOG2_STATIC.p(),
                        &VectorElementOfImplCorpusTypeAllocator::size(
                            &raw const (*space_stats).free_list_stats.free_size,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                53,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_empty_heap_detailed_statisitcs_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"EmptyHeapDetailedStatisitcs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrHeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest>,
                >(TestFactoryImplVtable::<
                    HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest,
                >::new_heap_statistics_collector_test_empty_heap_detailed_statisitcs_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest),
    pub setup: unsafe fn(
        *mut HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTestVtable {
        destroy: HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const SIZE: usize> {
    pub array: [i8; SIZE],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle::<
            GCed<1>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        rt::object!(
            HeapStatistics,
            detailed_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Detailed
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DetailLevel, DetailLevel>(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &DetailLevel::Detailed,
                &raw const (*detailed_stats).detail_level,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        76,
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
                c"kPageSize".as_ptr(),
                c"detailed_stats.committed_size_bytes".as_ptr(),
                PAGE_SIZE_STATIC.p(),
                &raw const (*detailed_stats).committed_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        77,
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
                c"kPageSize".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                PAGE_SIZE_STATIC.p(),
                &raw const (*detailed_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        78,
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
                c"used_size".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                USED_SIZE_STATIC.p(),
                &raw const (*detailed_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        79,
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
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        80,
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
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"detailed_stats.space_stats.size()".as_ptr(),
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
                &VectorSpaceStatistics::size(&raw const (*detailed_stats).space_stats),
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut found_non_empty_space = false;
        for space_stats in rt::each(
            VectorSpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i,
            VectorSpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i,
        ) {
            if VectorPageStatistics::empty(&raw const (*space_stats).page_stats) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.committed_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).committed_size_bytes,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                86,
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
                        c"space_stats.resident_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).resident_size_bytes,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                87,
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
                        c"space_stats.used_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).used_size_bytes,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                88,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_string(
                    &raw mut gtest_ar,
                    c"\"LargePageSpace\"".as_ptr(),
                    c"space_stats.name".as_ptr(),
                    rt::literal(b"LargePageSpace\0"),
                    &raw const (*space_stats).name,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            91,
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
                        assertion_result: AssertionResult::from_bool(found_non_empty_space),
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
                                __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size: 69,
                                _of: std::marker::PhantomData,
                            },
                            92,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found_non_empty_space".as_ptr(),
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
            found_non_empty_space = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kPageSize".as_ptr(),
                    c"space_stats.committed_size_bytes".as_ptr(),
                    PAGE_SIZE_STATIC.p(),
                    &raw const (*space_stats).committed_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            94,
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
                    c"kPageSize".as_ptr(),
                    c"space_stats.resident_size_bytes".as_ptr(),
                    PAGE_SIZE_STATIC.p(),
                    &raw const (*space_stats).resident_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            95,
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
                    c"used_size".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    USED_SIZE_STATIC.p(),
                    &raw const (*space_stats).used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            96,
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
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &VectorPageStatistics::size(&raw const (*space_stats).page_stats),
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            97,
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
                    c"kPageSize".as_ptr(),
                    c"space_stats.page_stats.back().committed_size_bytes".as_ptr(),
                    PAGE_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .committed_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            98,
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
                    c"kPageSize".as_ptr(),
                    c"space_stats.page_stats.back().resident_size_bytes".as_ptr(),
                    PAGE_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .resident_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            99,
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
                    c"used_size".as_ptr(),
                    c"space_stats.page_stats.back().used_size_bytes".as_ptr(),
                    USED_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_non_empty_space),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_non_empty_space".as_ptr(),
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

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_non_empty_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestNonEmptyNormalPageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NonEmptyNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrHeapStatisticsCollectorTestNonEmptyNormalPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapStatisticsCollectorTestNonEmptyNormalPageTest>>(TestFactoryImplVtable::<HeapStatisticsCollectorTestNonEmptyNormalPageTest>::new_heap_statistics_collector_test_non_empty_normal_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const USED_SIZE: usize = 16;

pub static USED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(USED_SIZE);

impl HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestNonEmptyNormalPageTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest),
    pub setup: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyNormalPageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestNonEmptyNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestNonEmptyNormalPageTestVtable {
        destroy: HeapStatisticsCollectorTestNonEmptyNormalPageTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestNonEmptyNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestNonEmptyNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestNonEmptyLargePageTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestNonEmptyLargePageTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle::<
            GCed<65536>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher65536,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        rt::object!(
            HeapStatistics,
            detailed_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Detailed
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DetailLevel, DetailLevel>(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &DetailLevel::Detailed,
                &raw const (*detailed_stats).detail_level,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        115,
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
                c"committed_size".as_ptr(),
                c"detailed_stats.committed_size_bytes".as_ptr(),
                COMMITTED_SIZE_STATIC.p(),
                &raw const (*detailed_stats).committed_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        116,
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
                c"committed_size".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                COMMITTED_SIZE_STATIC.p(),
                &raw const (*detailed_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        117,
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
                c"used_size".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                TEST_BODY_USED_SIZE_STATIC.p(),
                &raw const (*detailed_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        118,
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
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        119,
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
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"detailed_stats.space_stats.size()".as_ptr(),
                NUMBER_OF_REGULAR_SPACES_STATIC.p(),
                &VectorSpaceStatistics::size(&raw const (*detailed_stats).space_stats),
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut found_non_empty_space = false;
        for space_stats in rt::each(
            VectorSpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i,
            VectorSpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i,
        ) {
            if VectorPageStatistics::empty(&raw const (*space_stats).page_stats) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.committed_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).committed_size_bytes,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                125,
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
                        c"space_stats.used_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).used_size_bytes,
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
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                126,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 15], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"LargePageSpace\"".as_ptr(),
                    c"space_stats.name".as_ptr(),
                    rt::literal(b"LargePageSpace\0"),
                    &raw const (*space_stats).name,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            129,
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
                        assertion_result: AssertionResult::from_bool(found_non_empty_space),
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
                                __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size: 69,
                                _of: std::marker::PhantomData,
                            },
                            130,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found_non_empty_space".as_ptr(),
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
            found_non_empty_space = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"committed_size".as_ptr(),
                    c"space_stats.committed_size_bytes".as_ptr(),
                    COMMITTED_SIZE_STATIC.p(),
                    &raw const (*space_stats).committed_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            132,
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
                    c"committed_size".as_ptr(),
                    c"space_stats.resident_size_bytes".as_ptr(),
                    COMMITTED_SIZE_STATIC.p(),
                    &raw const (*space_stats).resident_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            133,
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
                    c"used_size".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    TEST_BODY_USED_SIZE_STATIC.p(),
                    &raw const (*space_stats).used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            134,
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
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &VectorPageStatistics::size(&raw const (*space_stats).page_stats),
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            135,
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
                    c"committed_size".as_ptr(),
                    c"space_stats.page_stats.back().committed_size_bytes".as_ptr(),
                    COMMITTED_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .committed_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            137,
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
                    c"committed_size".as_ptr(),
                    c"space_stats.page_stats.back().resident_size_bytes".as_ptr(),
                    COMMITTED_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .resident_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            139,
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
                    c"used_size".as_ptr(),
                    c"space_stats.page_stats.back().used_size_bytes".as_ptr(),
                    TEST_BODY_USED_SIZE_STATIC.p(),
                    &raw const (*VectorPageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .used_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            140,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_non_empty_space),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_non_empty_space".as_ptr(),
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

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_non_empty_large_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestNonEmptyLargePageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NonEmptyLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrHeapStatisticsCollectorTestNonEmptyLargePageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapStatisticsCollectorTestNonEmptyLargePageTest>>(TestFactoryImplVtable::<HeapStatisticsCollectorTestNonEmptyLargePageTest>::new_heap_statistics_collector_test_non_empty_large_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_USED_SIZE: usize = 65544;

pub static TEST_BODY_USED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(TEST_BODY_USED_SIZE);

pub const COMMITTED_SIZE: usize = 65616;

pub static COMMITTED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(COMMITTED_SIZE);

impl HeapStatisticsCollectorTestNonEmptyLargePageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestNonEmptyLargePageTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest),
    pub setup: unsafe fn(*mut HeapStatisticsCollectorTestNonEmptyLargePageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestNonEmptyLargePageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestNonEmptyLargePageTestVtable {
        destroy: HeapStatisticsCollectorTestNonEmptyLargePageTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestNonEmptyLargePageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestNonEmptyLargePageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        rt::object!(
            holder = BasicPersistent1GCed::construct_1(
                make_garbage_collected_allocation_handle::<
                    GCed<1>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4,
                    0,
                >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(
                    &raw const (*this).base.base
                ))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() })
            )
        );
        TestWithHeap::conservative_memory_discarding_gc(&raw mut (*this).base.base);
        rt::object!(
            HeapStatistics,
            brief_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Brief
            )
        );
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_usize(
                &raw mut gtest_ar,
                c"brief_stats.committed_size_bytes".as_ptr(),
                c"brief_stats.resident_size_bytes".as_ptr(),
                &raw const (*brief_stats).committed_size_bytes,
                &raw const (*brief_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        155,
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
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_brief_statistics_with_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BriefStatisticsWithDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest>>(TestFactoryImplVtable::<HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest>::new_heap_statistics_collector_test_brief_statistics_with_discarding_on_normal_page_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest),
    pub setup: unsafe fn(
        *mut HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTestVtable {
        destroy: HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        make_garbage_collected_allocation_handle::<
            GCed<1>,
            MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4,
            0,
        >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(&raw const (*this).base.base)));
        // NoHeapPointers: make the test deterministic, not depend on what the
        // compiler does with the stack.
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: CollectionType::Minor,
                stack_state: EmbedderStackState::NoHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
        rt::object!(
            HeapStatistics,
            brief_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Brief
            )
        );
        // Pooled memory, since it wasn't discarded by the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_u32_3(
                &raw mut gtest_ar,
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"0u".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &0,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Pooled memory is committed and resident.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"brief_stats.resident_size_bytes".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &raw const (*brief_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        178,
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
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"brief_stats.committed_size_bytes".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &raw const (*brief_stats).committed_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // But not allocated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"brief_stats.used_size_bytes".as_ptr(),
                c"0u".as_ptr(),
                &raw const (*brief_stats).used_size_bytes,
                &0,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Pooled memory goes away when discarding, and is not accounted for once
        // discarded.
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: CollectionType::Minor,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
        {
            rt::temp!(t, HeapStatistics);
            HeapBase::collect_statistics(
                t.p(),
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Brief,
            );
            HeapStatistics::assign_move(brief_stats, t.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        192,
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
                c"brief_stats.resident_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        193,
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
                c"brief_stats.committed_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).committed_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        194,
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
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_brief_statistics_without_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BriefStatisticsWithoutDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    160,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                160,
            ),
            UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest,
                        >::new_heap_statistics_collector_test_brief_statistics_without_discarding_on_normal_page_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest),
    pub setup: unsafe fn(
        *mut HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTestVtable {
        destroy: HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

impl HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        rt::object!(
            holder = BasicPersistent1GCed::construct_1(
                make_garbage_collected_allocation_handle::<
                    GCed<1>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_4,
                    0,
                >(heap::Heap::get_allocation_handle(TestWithHeap::get_heap(
                    &raw const (*this).base.base
                ))),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_173_VALUE.p() })
            )
        );
        TestWithHeap::conservative_memory_discarding_gc(&raw mut (*this).base.base);
        rt::object!(
            HeapStatistics,
            detailed_stats = HeapBase::collect_statistics(
                Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
                DetailLevel::Detailed
            )
        );
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_usize(
                &raw mut gtest_ar,
                c"detailed_stats.committed_size_bytes".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                &raw const (*detailed_stats).committed_size_bytes,
                &raw const (*detailed_stats).resident_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        210,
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
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut found_page = false;
        for space_stats in rt::each(
            VectorSpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i,
            VectorSpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i,
        ) {
            if (*space_stats).committed_size_bytes == 0 {
                continue;
            }
            // We should find a single page here that contains memory that was
            // discarded.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &VectorPageStatistics::size(&raw const (*space_stats).page_stats),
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let page_stats = VectorPageStatistics::index_const(&raw const (*space_stats).page_stats, 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_gt_usize_usize(
                    &raw mut gtest_ar,
                    c"page_stats.committed_size_bytes".as_ptr(),
                    c"page_stats.resident_size_bytes".as_ptr(),
                    &raw const (*page_stats).committed_size_bytes,
                    &raw const (*page_stats).resident_size_bytes,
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
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            found_page = true;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_page),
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
                            __data: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        223,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_page".as_ptr(),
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

pub static HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_detailed_statistics_with_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"HeapStatisticsCollectorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DetailedStatisticsWithDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_heap_statistics_collector_test(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrHeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest,
                        >::new_heap_statistics_collector_test_detailed_statistics_with_discarding_on_normal_page_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HeapStatisticsCollectorTest::construct(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HeapStatisticsCollectorTest::destroy(this as *mut HeapStatisticsCollectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTestVtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest),
    pub set_up: unsafe fn(*mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest),
    pub tear_down: unsafe fn(*mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest),
    pub test_body: unsafe fn(*mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest),
    pub setup: unsafe fn(
        *mut HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTestVtable {
        destroy: HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest::destroy,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
