// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::heap_statistics::HeapStatistics;
use crate::include::cppgc::persistent::BasicPersistent_GCed_1_StrongPersistentPolicy;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_59fa_b59fa, make_unique_T_712, unique_ptr_59d4, unique_ptr_9e95, unique_ptr_aed6, unique_ptr_c0d6,
    unique_ptr_c248, unique_ptr_dec1,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_PageStatistics, vector_SpaceStatistics};
use crate::lib::source_location::source_location;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::globals::{kPageSizeLog2_, kPageSize_};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap_kNumberOfRegularSpaces_;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_GCed_65536, cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_4d763, __Cr_source_location___impl_value_73003,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_usize_usize, CmpHelperNE_i8_array_string, CmpHelperNE_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_HeapStatisticsCollectorTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest),
    pub Setup: unsafe fn(*mut HeapStatisticsCollectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_VTABLE: rt::Const<(rt::VTable<HeapStatisticsCollectorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapStatisticsCollectorTest_vtable {
            destroy: HeapStatisticsCollectorTest::dtor,
            delete: |p0| unsafe {
                HeapStatisticsCollectorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapStatisticsCollectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const HeapStatisticsCollectorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test),
    pub Setup: unsafe fn(
        *mut HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_vtable {
        destroy: HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(brief_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            brief_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kBrief,
        );
        let _brief_stats = rt::guard(brief_stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_d2f41(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kBrief".as_ptr(),
                c"brief_stats.detail_level".as_ptr(),
                &HeapStatistics::kBrief,
                &raw const (*brief_stats).detail_level,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_SpaceStatistics::empty(
                    &raw const (*brief_stats).space_stats,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"brief_stats.space_stats.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_test_info_() {
    *HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e95);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyHeapBriefStatisitcs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_9e95::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test>,
                >(TestFactoryImpl::<
                    HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test,
                >::internal_new_69a4d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_EmptyHeapBriefStatisitcs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test),
    pub Setup: unsafe fn(
        *mut HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_vtable {
        destroy: HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(detailed_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            detailed_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kDetailed,
        );
        let _detailed_stats = rt::guard(detailed_stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_d2f41(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &HeapStatistics::kDetailed,
                &raw const (*detailed_stats).detail_level,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).used_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).used_size_bytes,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"detailed_stats.space_stats.size()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &vector_SpaceStatistics::size(&raw const (*detailed_stats).space_stats),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        for space_stats in rt::each(
            vector_SpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i_,
            vector_SpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i_,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    &0,
                    &raw const (*space_stats).used_size_bytes,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            42,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    &0,
                    &raw const (*space_stats).used_size_bytes,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(vector_PageStatistics::empty(
                        &raw const (*space_stats).page_stats,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_25, basic_string<i8>);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size_: 69,
                                _of: std::marker::PhantomData,
                            },
                            44,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_25.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"space_stats.page_stats.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_25.live()
                            }),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*space_stats).name, c"LargePageSpace".as_ptr()) {
                // Large page space has no free list.
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_ElementOfImplCorpusType::empty(
                            &raw const (*space_stats).free_list_stats.bucket_size,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_29, basic_string<i8>);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_28.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                    _of: std::marker::PhantomData,
                                },
                                47,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_29.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.bucket_size.empty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_29.live()
                                }),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_ElementOfImplCorpusType::empty(
                            &raw const (*space_stats).free_list_stats.free_count,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_30, Message);
                            rt::temp!(t_33, basic_string<i8>);
                            rt::temp!(t_32, AssertHelper);
                            Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                    _of: std::marker::PhantomData,
                                },
                                48,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_33.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.free_count.empty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_33.live()
                                }),
                            );
                            AssertHelper::op_assign(t_32.live(), a_31);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(vector_ElementOfImplCorpusType::empty(
                            &raw const (*space_stats).free_list_stats.free_size,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_34, Message);
                            rt::temp!(t_37, basic_string<i8>);
                            rt::temp!(t_36, AssertHelper);
                            Message::ctor(t_34.p());
                            let a_35 = t_34.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_36.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                    _of: std::marker::PhantomData,
                                },
                                49,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_37.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"space_stats.free_list_stats.free_size.empty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_37.live()
                                }),
                            );
                            AssertHelper::op_assign(t_36.live(), a_35);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.bucket_size.size()".as_ptr(),
                        kPageSizeLog2_.p(),
                        &vector_ElementOfImplCorpusType::size(&raw const (*space_stats).free_list_stats.bucket_size),
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_38, Message);
                            rt::temp!(t_40, AssertHelper);
                            Message::ctor(t_38.p());
                            let a_39 = t_38.live() as *const Message;
                            AssertHelper::ctor(
                                t_40.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                51,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_40.live(), a_39);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.free_count.size()".as_ptr(),
                        kPageSizeLog2_.p(),
                        &vector_ElementOfImplCorpusType::size(&raw const (*space_stats).free_list_stats.free_count),
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_41, Message);
                            rt::temp!(t_43, AssertHelper);
                            Message::ctor(t_41.p());
                            let a_42 = t_41.live() as *const Message;
                            AssertHelper::ctor(
                                t_43.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                52,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_43.live(), a_42);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"kPageSizeLog2".as_ptr(),
                        c"space_stats.free_list_stats.free_size.size()".as_ptr(),
                        kPageSizeLog2_.p(),
                        &vector_ElementOfImplCorpusType::size(&raw const (*space_stats).free_list_stats.free_size),
                    );
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_44, Message);
                            rt::temp!(t_46, AssertHelper);
                            Message::ctor(t_44.p());
                            let a_45 = t_44.live() as *const Message;
                            AssertHelper::ctor(
                                t_46.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                53,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_46.live(), a_45);
                        }
                    }
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_test_info_() {
    *HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aed6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyHeapDetailedStatisitcs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_aed6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test>,
                >(TestFactoryImpl::<
                    HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test,
                >::internal_new_19fe9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_EmptyHeapDetailedStatisitcs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const Size: usize> {
    pub array_: [i8; Size],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_NonEmptyNormalPage_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test),
    pub Setup:
        unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyNormalPage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_vtable {
        destroy: HeapStatisticsCollectorTest_NonEmptyNormalPage_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_NonEmptyNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_NonEmptyNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_NonEmptyNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
        );
        rt::local!(detailed_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            detailed_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kDetailed,
        );
        let _detailed_stats = rt::guard(detailed_stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_d2f41(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &HeapStatistics::kDetailed,
                &raw const (*detailed_stats).detail_level,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kPageSize".as_ptr(),
                c"detailed_stats.committed_size_bytes".as_ptr(),
                kPageSize_.p(),
                &raw const (*detailed_stats).committed_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kPageSize".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                kPageSize_.p(),
                &raw const (*detailed_stats).resident_size_bytes,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"used_size".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size_.p(),
                &raw const (*detailed_stats).used_size_bytes,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"detailed_stats.space_stats.size()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &vector_SpaceStatistics::size(&raw const (*detailed_stats).space_stats),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let mut found_non_empty_space = false;
        for space_stats in rt::each(
            vector_SpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i_,
            vector_SpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i_,
        ) {
            if vector_PageStatistics::empty(&raw const (*space_stats).page_stats) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.committed_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).committed_size_bytes,
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_19, Message);
                            rt::temp!(t_21, AssertHelper);
                            Message::ctor(t_19.p());
                            let a_20 = t_19.live() as *const Message;
                            AssertHelper::ctor(
                                t_21.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                86,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_21.live(), a_20);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.resident_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).resident_size_bytes,
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                87,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.used_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).used_size_bytes,
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_25, Message);
                            rt::temp!(t_27, AssertHelper);
                            Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const Message;
                            AssertHelper::ctor(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                88,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_27.live(), a_26);
                        }
                    }
                }
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_i8_array_string(
                    &raw mut gtest_ar,
                    c"\"LargePageSpace\"".as_ptr(),
                    c"space_stats.name".as_ptr(),
                    c"LargePageSpace".as_ptr() as *const [i8; 15],
                    &raw const (*space_stats).name,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            91,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(found_non_empty_space),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_31, Message);
                        rt::temp!(t_34, basic_string<i8>);
                        rt::temp!(t_33, AssertHelper);
                        Message::ctor(t_31.p());
                        let a_32 = t_31.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_33.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size_: 69,
                                _of: std::marker::PhantomData,
                            },
                            92,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_34.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found_non_empty_space".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_34.live()
                            }),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            found_non_empty_space = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kPageSize".as_ptr(),
                    c"space_stats.committed_size_bytes".as_ptr(),
                    kPageSize_.p(),
                    &raw const (*space_stats).committed_size_bytes,
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            94,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kPageSize".as_ptr(),
                    c"space_stats.resident_size_bytes".as_ptr(),
                    kPageSize_.p(),
                    &raw const (*space_stats).resident_size_bytes,
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            95,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"used_size".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size_.p(),
                    &raw const (*space_stats).used_size_bytes,
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            96,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &vector_PageStatistics::size(&raw const (*space_stats).page_stats),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kPageSize".as_ptr(),
                    c"space_stats.page_stats.back().committed_size_bytes".as_ptr(),
                    kPageSize_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .committed_size_bytes,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_47, Message);
                        rt::temp!(t_49, AssertHelper);
                        Message::ctor(t_47.p());
                        let a_48 = t_47.live() as *const Message;
                        AssertHelper::ctor(
                            t_49.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            98,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_49.live(), a_48);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kPageSize".as_ptr(),
                    c"space_stats.page_stats.back().resident_size_bytes".as_ptr(),
                    kPageSize_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .resident_size_bytes,
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_50, Message);
                        rt::temp!(t_52, AssertHelper);
                        Message::ctor(t_50.p());
                        let a_51 = t_50.live() as *const Message;
                        AssertHelper::ctor(
                            t_52.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            99,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_52.live(), a_51);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"used_size".as_ptr(),
                    c"space_stats.page_stats.back().used_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .used_size_bytes,
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_53, Message);
                        rt::temp!(t_55, AssertHelper);
                        Message::ctor(t_53.p());
                        let a_54 = t_53.live() as *const Message;
                        AssertHelper::ctor(
                            t_55.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_55.live(), a_54);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_non_empty_space),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_59, basic_string<i8>);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_59.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_non_empty_space".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_59.live()
                        }),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_test_info_() {
    *HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonEmptyNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_c0d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapStatisticsCollectorTest_NonEmptyNormalPage_Test>>(
                    TestFactoryImpl::<HeapStatisticsCollectorTest_NonEmptyNormalPage_Test>::internal_new_4c71d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_NonEmptyNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

pub const HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size: usize = 16;

pub static HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size_: rt::Const<usize> =
    rt::Const::new(HeapStatisticsCollectorTest_NonEmptyNormalPage_Test_TestBody_used_size);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_NonEmptyLargePage_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_NonEmptyLargePage_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test),
    pub Setup:
        unsafe fn(*mut HeapStatisticsCollectorTest_NonEmptyLargePage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_NonEmptyLargePage_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_NonEmptyLargePage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_NonEmptyLargePage_Test_vtable {
        destroy: HeapStatisticsCollectorTest_NonEmptyLargePage_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_NonEmptyLargePage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_NonEmptyLargePage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_NonEmptyLargePage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_NonEmptyLargePage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_GCed_65536(crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(
            &raw const (*this).base.base,
        )));
        rt::local!(detailed_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            detailed_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kDetailed,
        );
        let _detailed_stats = rt::guard(detailed_stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_d2f41(
                &raw mut gtest_ar,
                c"HeapStatistics::DetailLevel::kDetailed".as_ptr(),
                c"detailed_stats.detail_level".as_ptr(),
                &HeapStatistics::kDetailed,
                &raw const (*detailed_stats).detail_level,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"committed_size".as_ptr(),
                c"detailed_stats.committed_size_bytes".as_ptr(),
                HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                &raw const (*detailed_stats).committed_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"committed_size".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                &raw const (*detailed_stats).resident_size_bytes,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"used_size".as_ptr(),
                c"detailed_stats.used_size_bytes".as_ptr(),
                HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size_.p(),
                &raw const (*detailed_stats).used_size_bytes,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"RawHeap::kNumberOfRegularSpaces".as_ptr(),
                c"detailed_stats.space_stats.size()".as_ptr(),
                RawHeap_kNumberOfRegularSpaces_.p(),
                &vector_SpaceStatistics::size(&raw const (*detailed_stats).space_stats),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let mut found_non_empty_space = false;
        for space_stats in rt::each(
            vector_SpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i_,
            vector_SpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i_,
        ) {
            if vector_PageStatistics::empty(&raw const (*space_stats).page_stats) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.committed_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).committed_size_bytes,
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_19, Message);
                            rt::temp!(t_21, AssertHelper);
                            Message::ctor(t_19.p());
                            let a_20 = t_19.live() as *const Message;
                            AssertHelper::ctor(
                                t_21.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                125,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_21.live(), a_20);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"space_stats.used_size_bytes".as_ptr(),
                        &0,
                        &raw const (*space_stats).used_size_bytes,
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                                126,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<15>(
                    &raw mut gtest_ar,
                    c"\"LargePageSpace\"".as_ptr(),
                    c"space_stats.name".as_ptr(),
                    c"LargePageSpace".as_ptr() as *const [i8; 15],
                    &raw const (*space_stats).name,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            129,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(found_non_empty_space),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_31, basic_string<i8>);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc"
                                    .as_ptr(),
                                __size_: 69,
                                _of: std::marker::PhantomData,
                            },
                            130,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_31.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found_non_empty_space".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_31.live()
                            }),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
            found_non_empty_space = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"committed_size".as_ptr(),
                    c"space_stats.committed_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                    &raw const (*space_stats).committed_size_bytes,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"committed_size".as_ptr(),
                    c"space_stats.resident_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                    &raw const (*space_stats).resident_size_bytes,
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            133,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"used_size".as_ptr(),
                    c"space_stats.used_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size_.p(),
                    &raw const (*space_stats).used_size_bytes,
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            134,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &vector_PageStatistics::size(&raw const (*space_stats).page_stats),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            135,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"committed_size".as_ptr(),
                    c"space_stats.page_stats.back().committed_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .committed_size_bytes,
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"committed_size".as_ptr(),
                    c"space_stats.page_stats.back().resident_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .resident_size_bytes,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_47, Message);
                        rt::temp!(t_49, AssertHelper);
                        Message::ctor(t_47.p());
                        let a_48 = t_47.live() as *const Message;
                        AssertHelper::ctor(
                            t_49.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_49.live(), a_48);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"used_size".as_ptr(),
                    c"space_stats.page_stats.back().used_size_bytes".as_ptr(),
                    HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size_.p(),
                    &raw const (*vector_PageStatistics::back_const(&raw const (*space_stats).page_stats))
                        .used_size_bytes,
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_50, Message);
                        rt::temp!(t_52, AssertHelper);
                        Message::ctor(t_50.p());
                        let a_51 = t_50.live() as *const Message;
                        AssertHelper::ctor(
                            t_52.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            140,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_52.live(), a_51);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_non_empty_space),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_non_empty_space".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_NonEmptyLargePage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_NonEmptyLargePage_Test_test_info_() {
    *HeapStatisticsCollectorTest_NonEmptyLargePage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c248);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonEmptyLargePage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_c248::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapStatisticsCollectorTest_NonEmptyLargePage_Test>>(
                    TestFactoryImpl::<HeapStatisticsCollectorTest_NonEmptyLargePage_Test>::internal_new_ed456(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_NonEmptyLargePage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

pub const HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size: usize = 65544;

pub static HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size_: rt::Const<usize> =
    rt::Const::new(HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_used_size);

pub const HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size: usize = 65616;

pub static HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size_: rt::Const<usize> =
    rt::Const::new(HeapStatisticsCollectorTest_NonEmptyLargePage_Test_TestBody_committed_size);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test),
    pub Setup: unsafe fn(
        *mut HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_vtable {
        destroy: HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Sweeper::CanDiscardMemory() {
            return;
        }
        rt::local!(holder, BasicPersistent_GCed_1_StrongPersistentPolicy);
        BasicPersistent_GCed_1_StrongPersistentPolicy::ctor_GCed_1_ptr(
            holder,
            cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73003.p() }),
        );
        let _holder = rt::guard(holder);
        TestWithHeap::ConservativeMemoryDiscardingGC(&raw mut (*this).base.base);
        rt::local!(brief_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            brief_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kBrief,
        );
        let _brief_stats = rt::guard(brief_stats);
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_usize(
                &raw mut gtest_ar,
                c"brief_stats.committed_size_bytes".as_ptr(),
                c"brief_stats.resident_size_bytes".as_ptr(),
                &raw const (*brief_stats).committed_size_bytes,
                &raw const (*brief_stats).resident_size_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_test_info_() {
    *HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BriefStatisticsWithDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_59d4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test>,
                >(TestFactoryImpl::<
                    HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test,
                >::internal_new_c4458());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_BriefStatisticsWithDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test),
    pub Setup: unsafe fn(
        *mut HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_vtable {
        destroy: HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Sweeper::CanDiscardMemory() {
            return;
        }
        cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
            crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
        );
        // kNoHeapPointers: make the test deterministic, not depend on what the
        // compiler does with the stack.
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: collection_type::kMinor,
                stack_state: embedder_stack_state::kNoHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kRetainMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
        rt::local!(brief_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            brief_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kBrief,
        );
        let _brief_stats = rt::guard(brief_stats);
        // Pooled memory, since it wasn't discarded by the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_usize_u32(
                &raw mut gtest_ar,
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"0u".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Pooled memory is committed and resident.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"brief_stats.resident_size_bytes".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &raw const (*brief_stats).resident_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                c"brief_stats.committed_size_bytes".as_ptr(),
                &raw const (*brief_stats).pooled_memory_size_bytes,
                &raw const (*brief_stats).committed_size_bytes,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // But not allocated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"brief_stats.used_size_bytes".as_ptr(),
                c"0u".as_ptr(),
                &raw const (*brief_stats).used_size_bytes,
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Pooled memory goes away when discarding, and is not accounted for once
        // discarded.
        Heap::CollectGarbage(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            GCConfig {
                collection_type: collection_type::kMinor,
                stack_state: embedder_stack_state::kMayContainHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kReleaseMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
        {
            rt::temp!(t_13, HeapStatistics);
            HeapBase::CollectStatistics(
                t_13.p(),
                Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))
                    as *mut HeapBase,
                HeapStatistics::kBrief,
            );
            HeapStatistics::op_assign(brief_stats, t_13.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.resident_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).resident_size_bytes,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.committed_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).committed_size_bytes,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"brief_stats.used_size_bytes".as_ptr(),
                &0,
                &raw const (*brief_stats).used_size_bytes,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_test_info_() {
    *HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dec1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BriefStatisticsWithoutDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                160,
            ),
            unique_ptr_dec1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test>,
                >(TestFactoryImpl::<
                    HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test,
                >::internal_new_a3a4b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_BriefStatisticsWithoutDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test {
    pub base: HeapStatisticsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_vtable {
    pub destroy: unsafe fn(*mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test),
    pub delete: unsafe fn(*mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test),
    pub SetUp: unsafe fn(*mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test),
    pub TearDown: unsafe fn(*mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test),
    pub TestBody: unsafe fn(*mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test),
    pub Setup: unsafe fn(
        *mut HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_VTABLE: rt::Const<(
    rt::VTable<HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_vtable {
        destroy: HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test::dtor,
        delete: |p0| unsafe {
            HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapStatisticsCollectorTest::ctor(this as *mut HeapStatisticsCollectorTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !Sweeper::CanDiscardMemory() {
            return;
        }
        rt::local!(holder, BasicPersistent_GCed_1_StrongPersistentPolicy);
        BasicPersistent_GCed_1_StrongPersistentPolicy::ctor_GCed_1_ptr(
            holder,
            cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
                crate::include::cppgc::heap::Heap::GetAllocationHandle(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4d763.p() }),
        );
        let _holder = rt::guard(holder);
        TestWithHeap::ConservativeMemoryDiscardingGC(&raw mut (*this).base.base);
        rt::local!(detailed_stats, HeapStatistics);
        HeapBase::CollectStatistics(
            detailed_stats,
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)) as *mut HeapBase,
            HeapStatistics::kDetailed,
        );
        let _detailed_stats = rt::guard(detailed_stats);
        // Do not enforce exact resident_size_bytes here as this is an implementation
        // detail of the sweeper.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_usize(
                &raw mut gtest_ar,
                c"detailed_stats.committed_size_bytes".as_ptr(),
                c"detailed_stats.resident_size_bytes".as_ptr(),
                &raw const (*detailed_stats).committed_size_bytes,
                &raw const (*detailed_stats).resident_size_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"detailed_stats.pooled_memory_size_bytes".as_ptr(),
                &0,
                &raw const (*detailed_stats).pooled_memory_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut found_page = false;
        for space_stats in rt::each(
            vector_SpaceStatistics::begin(&raw mut (*detailed_stats).space_stats).__i_,
            vector_SpaceStatistics::end(&raw mut (*detailed_stats).space_stats).__i_,
        ) {
            if (*space_stats).committed_size_bytes == 0 {
                continue;
            }
            // We should find a single page here that contains memory that was
            // discarded.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"space_stats.page_stats.size()".as_ptr(),
                    &1,
                    &vector_PageStatistics::size(&raw const (*space_stats).page_stats),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            let page_stats = vector_PageStatistics::op_index_const(&raw const (*space_stats).page_stats, 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGT_usize_usize(
                    &raw mut gtest_ar,
                    c"page_stats.committed_size_bytes".as_ptr(),
                    c"page_stats.resident_size_bytes".as_ptr(),
                    &raw const (*page_stats).committed_size_bytes,
                    &raw const (*page_stats).resident_size_bytes,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            found_page = true;
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_page),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        223,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_page".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_test_info_() {
    *HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_59fa_b59fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapStatisticsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DetailedStatisticsWithDiscardingOnNormalPage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_HeapStatisticsCollectorTest(),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<HeapStatisticsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-statistics-collector-unittest.cc".as_ptr(),
                199,
            ),
            __Cr_unique_ptr_59fa_b59fa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test>,
                >(TestFactoryImpl::<
                    HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test,
                >::internal_new_7c922());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapStatisticsCollectorTest_DetailedStatisticsWithDiscardingOnNormalPage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapStatisticsCollectorTest::dtor(this as *mut HeapStatisticsCollectorTest); }
}
