// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::heap_statistics::{DetailLevel, HeapStatistics};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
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
use crate::lib::string::{eq_str, string};
use crate::src::heap::cppgc_internal::globals::{LARGE_OBJECT_SIZE_THRESHOLD, PAGE_SIZE_LOG2_STATIC, PAGE_SIZE_STATIC};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::raw_heap::NUMBER_OF_REGULAR_SPACES_STATIC;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_397_VALUE, SOURCE_LOCATION_IMPL_535_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_string, cmp_helper_ne_u32_3,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_statistics_collector_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_gt_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest {
    pub base: TestWithHeap,
}

rt::derives!(HeapStatisticsCollectorTest, base: TestWithHeap);

impl HeapStatisticsCollectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_STATISTICS_COLLECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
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
        type_info: ptr::null(),
        slots: HeapStatisticsCollectorTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            HeapStatistics,
            brief_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Brief)
        );
        expect_eq!(
            Ptr::to(&mut DetailLevel::Brief),
            brief_stats.detail_level.p(),
            DetailLevel,
            DetailLevel,
            c"HeapStatistics::DetailLevel::kBrief",
            c"brief_stats.detail_level",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            24
        );
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.used_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            25
        );
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.used_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            26
        );
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            27
        );
        expect_true_2!(
            brief_stats.space_stats.empty(),
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            c"brief_stats.space_stats.empty()",
            28
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyHeapBriefStatisitcs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 21), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest>(TestFactoryImpl::<HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest>::new_heap_statistics_collector_test_empty_heap_brief_statisitcs_test())).0).release().cast())
    };
}

impl HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_BRIEF_STATISITCS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestEmptyHeapBriefStatisitcsTestVtable {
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
pub struct HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            HeapStatistics,
            detailed_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Detailed)
        );
        expect_eq!(
            Ptr::to(&mut DetailLevel::Detailed),
            detailed_stats.detail_level.p(),
            DetailLevel,
            DetailLevel,
            c"HeapStatistics::DetailLevel::kDetailed",
            c"detailed_stats.detail_level",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            35
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.used_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            36
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.used_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            37
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            38
        );
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut detailed_stats.space_stats.size()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"detailed_stats.space_stats.size()",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            39
        );
        for space_stats in
            rt::each(detailed_stats.space_stats.begin_mut().__i, detailed_stats.space_stats.end_mut().__i)
        {
            expect_eq!(
                Ptr::to(&mut 0),
                space_stats.used_size_bytes.p(),
                u32,
                usize,
                c"0u",
                c"space_stats.used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                42
            );
            expect_eq!(
                Ptr::to(&mut 0),
                space_stats.used_size_bytes.p(),
                u32,
                usize,
                c"0u",
                c"space_stats.used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                43
            );
            expect_true!(
                space_stats.page_stats.empty(),
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                c"space_stats.page_stats.empty()",
                44
            );
            if eq_str(space_stats.name.p(), c"LargePageSpace".p()) {
                // Large page space has no free list.
                expect_true!(
                    space_stats.free_list_stats.bucket_size.empty(),
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    c"space_stats.free_list_stats.bucket_size.empty()",
                    47
                );
                expect_true!(
                    space_stats.free_list_stats.free_count.empty(),
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    c"space_stats.free_list_stats.free_count.empty()",
                    48
                );
                expect_true_2!(
                    space_stats.free_list_stats.free_size.empty(),
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    c"space_stats.free_list_stats.free_size.empty()",
                    49
                );
            } else {
                expect_eq!(
                    PAGE_SIZE_LOG2_STATIC.p(),
                    Ptr::to(&mut space_stats.free_list_stats.bucket_size.size()),
                    usize,
                    usize,
                    c"kPageSizeLog2",
                    c"space_stats.free_list_stats.bucket_size.size()",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    51
                );
                expect_eq!(
                    PAGE_SIZE_LOG2_STATIC.p(),
                    Ptr::to(&mut space_stats.free_list_stats.free_count.size()),
                    usize,
                    usize,
                    c"kPageSizeLog2",
                    c"space_stats.free_list_stats.free_count.size()",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    52
                );
                expect_eq_2!(
                    PAGE_SIZE_LOG2_STATIC.p(),
                    Ptr::to(&mut space_stats.free_list_stats.free_size.size()),
                    usize,
                    usize,
                    c"kPageSizeLog2",
                    c"space_stats.free_list_stats.free_size.size()",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    53
                );
            }
        }
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_empty_heap_detailed_statisitcs_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyHeapDetailedStatisitcs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 31)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 31), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 31), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest>(TestFactoryImpl::<HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest>::new_heap_statistics_collector_test_empty_heap_detailed_statisitcs_test())).0).release().cast())
    };
}

impl HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_STATISTICS_COLLECTOR_TEST_EMPTY_HEAP_DETAILED_STATISITCS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestEmptyHeapDetailedStatisitcsTestVtable {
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
pub struct GCed<const SIZE: usize> {
    pub array: [i8; SIZE],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestNonEmptyNormalPageTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCed<1>>(self.get_heap().get_allocation_handle());
        rt::object!(
            HeapStatistics,
            detailed_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Detailed)
        );
        expect_eq!(
            Ptr::to(&mut DetailLevel::Detailed),
            detailed_stats.detail_level.p(),
            DetailLevel,
            DetailLevel,
            c"HeapStatistics::DetailLevel::kDetailed",
            c"detailed_stats.detail_level",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            76
        );
        expect_eq!(
            PAGE_SIZE_STATIC.p(),
            detailed_stats.committed_size_bytes.p(),
            usize,
            usize,
            c"kPageSize",
            c"detailed_stats.committed_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            77
        );
        expect_eq!(
            PAGE_SIZE_STATIC.p(),
            detailed_stats.resident_size_bytes.p(),
            usize,
            usize,
            c"kPageSize",
            c"detailed_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            78
        );
        expect_eq!(
            USED_SIZE_STATIC.p(),
            detailed_stats.used_size_bytes.p(),
            usize,
            usize,
            c"used_size",
            c"detailed_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            79
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            80
        );
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut detailed_stats.space_stats.size()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"detailed_stats.space_stats.size()",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            81
        );
        let mut found_non_empty_space = false;
        for space_stats in
            rt::each(detailed_stats.space_stats.begin_mut().__i, detailed_stats.space_stats.end_mut().__i)
        {
            if space_stats.page_stats.empty() {
                expect_eq!(
                    Ptr::to(&mut 0),
                    space_stats.committed_size_bytes.p(),
                    u32,
                    usize,
                    c"0u",
                    c"space_stats.committed_size_bytes",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    86
                );
                expect_eq!(
                    Ptr::to(&mut 0),
                    space_stats.resident_size_bytes.p(),
                    u32,
                    usize,
                    c"0u",
                    c"space_stats.resident_size_bytes",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    87
                );
                expect_eq!(
                    Ptr::to(&mut 0),
                    space_stats.used_size_bytes.p(),
                    u32,
                    usize,
                    c"0u",
                    c"space_stats.used_size_bytes",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    88
                );
                continue;
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_string(c"\"LargePageSpace\"".p(), c"space_stats.name".p(), Ptr::new(rt::literal(b"LargePageSpace\0")), space_stats.name.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(),
                            91,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false!(
                found_non_empty_space,
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                c"found_non_empty_space",
                92
            );
            found_non_empty_space = true;
            expect_eq!(
                PAGE_SIZE_STATIC.p(),
                space_stats.committed_size_bytes.p(),
                usize,
                usize,
                c"kPageSize",
                c"space_stats.committed_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                94
            );
            expect_eq!(
                PAGE_SIZE_STATIC.p(),
                space_stats.resident_size_bytes.p(),
                usize,
                usize,
                c"kPageSize",
                c"space_stats.resident_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                95
            );
            expect_eq!(
                USED_SIZE_STATIC.p(),
                space_stats.used_size_bytes.p(),
                usize,
                usize,
                c"used_size",
                c"space_stats.used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                96
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut space_stats.page_stats.size()),
                u32,
                usize,
                c"1u",
                c"space_stats.page_stats.size()",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                97
            );
            expect_eq!(
                PAGE_SIZE_STATIC.p(),
                space_stats.page_stats.back().committed_size_bytes.p(),
                usize,
                usize,
                c"kPageSize",
                c"space_stats.page_stats.back().committed_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                98
            );
            expect_eq!(
                PAGE_SIZE_STATIC.p(),
                space_stats.page_stats.back().resident_size_bytes.p(),
                usize,
                usize,
                c"kPageSize",
                c"space_stats.page_stats.back().resident_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                99
            );
            expect_eq_2!(
                USED_SIZE_STATIC.p(),
                space_stats.page_stats.back().used_size_bytes.p(),
                usize,
                usize,
                c"used_size",
                c"space_stats.page_stats.back().used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                100
            );
        }
        expect_true_2!(
            found_non_empty_space,
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            c"found_non_empty_space",
            102
        );
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_non_empty_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonEmptyNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 69), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestNonEmptyNormalPageTest>(TestFactoryImpl::<HeapStatisticsCollectorTestNonEmptyNormalPageTest>::new_heap_statistics_collector_test_non_empty_normal_page_test())).0).release().cast())
    };
}

pub const USED_SIZE: usize = (1 + size_of::<HeapObjectHeader>() + 7) & 0xfffffffffffffff8;

pub static USED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(USED_SIZE);

impl HeapStatisticsCollectorTestNonEmptyNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_NORMAL_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestNonEmptyNormalPageTestVtable {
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
pub struct HeapStatisticsCollectorTestNonEmptyLargePageTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestNonEmptyLargePageTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestNonEmptyLargePageTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCed<65536>>(self.get_heap().get_allocation_handle());
        rt::object!(
            HeapStatistics,
            detailed_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Detailed)
        );
        expect_eq!(
            Ptr::to(&mut DetailLevel::Detailed),
            detailed_stats.detail_level.p(),
            DetailLevel,
            DetailLevel,
            c"HeapStatistics::DetailLevel::kDetailed",
            c"detailed_stats.detail_level",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            115
        );
        expect_eq!(
            COMMITTED_SIZE_STATIC.p(),
            detailed_stats.committed_size_bytes.p(),
            usize,
            usize,
            c"committed_size",
            c"detailed_stats.committed_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            116
        );
        expect_eq!(
            COMMITTED_SIZE_STATIC.p(),
            detailed_stats.resident_size_bytes.p(),
            usize,
            usize,
            c"committed_size",
            c"detailed_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            117
        );
        expect_eq!(
            TEST_BODY_USED_SIZE_STATIC.p(),
            detailed_stats.used_size_bytes.p(),
            usize,
            usize,
            c"used_size",
            c"detailed_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            118
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            119
        );
        expect_eq!(
            NUMBER_OF_REGULAR_SPACES_STATIC.p(),
            Ptr::to(&mut detailed_stats.space_stats.size()),
            usize,
            usize,
            c"RawHeap::kNumberOfRegularSpaces",
            c"detailed_stats.space_stats.size()",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            120
        );
        let mut found_non_empty_space = false;
        for space_stats in
            rt::each(detailed_stats.space_stats.begin_mut().__i, detailed_stats.space_stats.end_mut().__i)
        {
            if space_stats.page_stats.empty() {
                expect_eq!(
                    Ptr::to(&mut 0),
                    space_stats.committed_size_bytes.p(),
                    u32,
                    usize,
                    c"0u",
                    c"space_stats.committed_size_bytes",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    125
                );
                expect_eq!(
                    Ptr::to(&mut 0),
                    space_stats.used_size_bytes.p(),
                    u32,
                    usize,
                    c"0u",
                    c"space_stats.used_size_bytes",
                    c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                    126
                );
                continue;
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 15], string, ()>(c"\"LargePageSpace\"".p(), c"space_stats.name".p(), Ptr::new(rt::literal(b"LargePageSpace\0")), space_stats.name.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(),
                            129,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false!(
                found_non_empty_space,
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                c"found_non_empty_space",
                130
            );
            found_non_empty_space = true;
            expect_eq!(
                COMMITTED_SIZE_STATIC.p(),
                space_stats.committed_size_bytes.p(),
                usize,
                usize,
                c"committed_size",
                c"space_stats.committed_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                132
            );
            expect_eq!(
                COMMITTED_SIZE_STATIC.p(),
                space_stats.resident_size_bytes.p(),
                usize,
                usize,
                c"committed_size",
                c"space_stats.resident_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                133
            );
            expect_eq!(
                TEST_BODY_USED_SIZE_STATIC.p(),
                space_stats.used_size_bytes.p(),
                usize,
                usize,
                c"used_size",
                c"space_stats.used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                134
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut space_stats.page_stats.size()),
                u32,
                usize,
                c"1u",
                c"space_stats.page_stats.size()",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                135
            );
            expect_eq!(
                COMMITTED_SIZE_STATIC.p(),
                space_stats.page_stats.back().committed_size_bytes.p(),
                usize,
                usize,
                c"committed_size",
                c"space_stats.page_stats.back().committed_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                137
            );
            expect_eq!(
                COMMITTED_SIZE_STATIC.p(),
                space_stats.page_stats.back().resident_size_bytes.p(),
                usize,
                usize,
                c"committed_size",
                c"space_stats.page_stats.back().resident_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                139
            );
            expect_eq_2!(
                TEST_BODY_USED_SIZE_STATIC.p(),
                space_stats.page_stats.back().used_size_bytes.p(),
                usize,
                usize,
                c"used_size",
                c"space_stats.page_stats.back().used_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                140
            );
        }
        expect_true_2!(
            found_non_empty_space,
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            c"found_non_empty_space",
            142
        );
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_non_empty_large_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonEmptyLargePage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 105), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestNonEmptyLargePageTest>(TestFactoryImpl::<HeapStatisticsCollectorTestNonEmptyLargePageTest>::new_heap_statistics_collector_test_non_empty_large_page_test())).0).release().cast())
    };
}

pub const TEST_BODY_USED_SIZE: usize =
    (LARGE_OBJECT_SIZE_THRESHOLD + size_of::<HeapObjectHeader>() + 7) & 0xfffffffffffffff8;

pub static TEST_BODY_USED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(TEST_BODY_USED_SIZE);

pub const COMMITTED_SIZE: usize = 65616;

pub static COMMITTED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(COMMITTED_SIZE);

impl HeapStatisticsCollectorTestNonEmptyLargePageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_STATISTICS_COLLECTOR_TEST_NON_EMPTY_LARGE_PAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestNonEmptyLargePageTestVtable {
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
pub struct HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    pub unsafe fn test_body(&self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        rt::object!(
            holder = BasicPersistent::<GCed<1>, StrongPersistentPolicy>::construct_1(
                make_garbage_collected::<GCed<1>>(self.get_heap().get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_535_VALUE.p() })
            )
        );
        self.conservative_memory_discarding_gc();
        rt::object!(
            HeapStatistics,
            brief_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Brief)
        );
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        expect_gt_2!(
            brief_stats.committed_size_bytes.p(),
            brief_stats.resident_size_bytes.p(),
            c"brief_stats.committed_size_bytes",
            c"brief_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            155
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            brief_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            156
        );
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_brief_statistics_with_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BriefStatisticsWithDiscardingOnNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 145), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest>(TestFactoryImpl::<HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest>::new_heap_statistics_collector_test_brief_statistics_with_discarding_on_normal_page_test())).0).release().cast())
    };
}

impl HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestBriefStatisticsWithDiscardingOnNormalPageTestVtable {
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
pub struct HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    pub unsafe fn test_body(&self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        make_garbage_collected::<GCed<1>>(self.get_heap().get_allocation_handle());
        // NoHeapPointers: make the test deterministic, not depend on what the
        // compiler does with the stack.
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig {
            collection_type: CollectionType::Minor,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
        rt::object!(
            HeapStatistics,
            brief_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Brief)
        );
        // Pooled memory, since it wasn't discarded by the sweeper.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_u32_3(c"brief_stats.pooled_memory_size_bytes".p(), c"0u".p(), brief_stats.pooled_memory_size_bytes.p(), Ptr::to(&mut 0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(),
                        175,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Pooled memory is committed and resident.
        expect_eq!(
            brief_stats.pooled_memory_size_bytes.p(),
            brief_stats.resident_size_bytes.p(),
            usize,
            usize,
            c"brief_stats.pooled_memory_size_bytes",
            c"brief_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            178
        );
        expect_eq!(
            brief_stats.pooled_memory_size_bytes.p(),
            brief_stats.committed_size_bytes.p(),
            usize,
            usize,
            c"brief_stats.pooled_memory_size_bytes",
            c"brief_stats.committed_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            180
        );
        // But not allocated.
        expect_eq!(
            brief_stats.used_size_bytes.p(),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"brief_stats.used_size_bytes",
            c"0u",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            182
        );
        // Pooled memory goes away when discarding, and is not accounted for once
        // discarded.
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig {
            collection_type: CollectionType::Minor,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::ReleaseMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
        {
            rt::object!(HeapStatistics, t = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Brief));
            brief_stats.assign_move(t);
        }
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            192
        );
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.resident_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            193
        );
        expect_eq!(
            Ptr::to(&mut 0),
            brief_stats.committed_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.committed_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            194
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            brief_stats.used_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"brief_stats.used_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            195
        );
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_brief_statistics_without_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BriefStatisticsWithoutDiscardingOnNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 160)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 160), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest>(TestFactoryImpl::<HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest>::new_heap_statistics_collector_test_brief_statistics_without_discarding_on_normal_page_test())).0).release().cast())
    };
}

impl HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            HEAP_STATISTICS_COLLECTOR_TEST_BRIEF_STATISTICS_WITHOUT_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestBriefStatisticsWithoutDiscardingOnNormalPageTestVtable {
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
pub struct HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    pub base: HeapStatisticsCollectorTest,
}

rt::derives!(HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest, base: HeapStatisticsCollectorTest);

impl HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    pub unsafe fn test_body(&self) {
        if !Sweeper::can_discard_memory() {
            return;
        }
        rt::object!(
            holder = BasicPersistent::<GCed<1>, StrongPersistentPolicy>::construct_1(
                make_garbage_collected::<GCed<1>>(self.get_heap().get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_397_VALUE.p() })
            )
        );
        self.conservative_memory_discarding_gc();
        rt::object!(
            HeapStatistics,
            detailed_stats = Heap::from_mut(self.get_heap()).collect_statistics(DetailLevel::Detailed)
        );
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        expect_gt_2!(
            detailed_stats.committed_size_bytes.p(),
            detailed_stats.resident_size_bytes.p(),
            c"detailed_stats.committed_size_bytes",
            c"detailed_stats.resident_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            210
        );
        expect_eq!(
            Ptr::to(&mut 0),
            detailed_stats.pooled_memory_size_bytes.p(),
            u32,
            usize,
            c"0u",
            c"detailed_stats.pooled_memory_size_bytes",
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            211
        );
        let mut found_page = false;
        for space_stats in
            rt::each(detailed_stats.space_stats.begin_mut().__i, detailed_stats.space_stats.end_mut().__i)
        {
            if space_stats.committed_size_bytes == 0 {
                continue;
            }
            // We should find a single page here that contains memory that was
            // discarded.
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut space_stats.page_stats.size()),
                u32,
                usize,
                c"1u",
                c"space_stats.page_stats.size()",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                218
            );
            let page_stats = space_stats.page_stats.index(0);
            expect_gt_2!(
                page_stats.committed_size_bytes.p(),
                page_stats.resident_size_bytes.p(),
                c"page_stats.committed_size_bytes",
                c"page_stats.resident_size_bytes",
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
                220
            );
            found_page = true;
        }
        expect_true_2!(
            found_page,
            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc",
            c"found_page",
            223
        );
    }
}

pub static HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_heap_statistics_collector_test_detailed_statistics_with_discarding_on_normal_page_test_test_info() {
    *HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapStatisticsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DetailedStatisticsWithDiscardingOnNormalPage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_heap_statistics_collector_test(), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 199), SuiteApiResolver::<HeapStatisticsCollectorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest>(TestFactoryImpl::<HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest>::new_heap_statistics_collector_test_detailed_statistics_with_discarding_on_normal_page_test())).0).release().cast())
    };
}

impl HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapStatisticsCollectorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            HEAP_STATISTICS_COLLECTOR_TEST_DETAILED_STATISTICS_WITH_DISCARDING_ON_NORMAL_PAGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapStatisticsCollectorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapStatisticsCollectorTestDetailedStatisticsWithDiscardingOnNormalPageTestVtable {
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
