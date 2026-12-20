// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/segmented-table-unittest.cc

use crate::include::v8_internal::NULL_ADDRESS_STATIC;
use crate::lib::memory::{
    UniquePtrSegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest,
    UniquePtrSegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest,
    UniquePtrSegmentedTableBaseTestAllocateAndFreeSegmentTest,
    UniquePtrSegmentedTableBaseTestAllocateMultipleSegmentsTest,
    UniquePtrSegmentedTableBaseTestInitializationAndTearDownTest, UniquePtrSegmentedTableBaseTestReadOnlySegmentsTest,
    UniquePtrSegmentedTableBaseTestSegmentBasePropertiesTest,
    UniquePtrSegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::OptionalSegmentBase;
use crate::lib::set::SetU32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::sandbox::segmented_table::{
    SEGMENT_SIZE_STATIC, SegmentedTableBase, SegmentedTableBaseSegmentBase, UnsealReadOnlySegmentScope,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_u32_usize, cmp_helper_lt_segment_base, cmp_helper_lt_usize_u32, cmp_helper_ne_segment_base,
    cmp_helper_ne_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSegmentedTable {
    pub base: SegmentedTableBase,
}

impl TestSegmentedTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if SegmentedTableBase::is_initialized(this as *const SegmentedTableBase) {
            SegmentedTableBase::tear_down(this as *mut SegmentedTableBase);
        }
    }
}

impl rt::Destroy for TestSegmentedTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSegmentedTable) { TestSegmentedTable::destroy(this) }
}

#[inline(never)]
pub unsafe fn read_memory(addr: usize) -> u8 { rt::load_volatile(addr as *const u8) }

#[inline(never)]
pub unsafe fn write_memory(addr: usize, value: u8) { rt::store_volatile(addr as *mut u8, value); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestSegmentBasePropertiesTest {
    pub base: Test,
}

impl SegmentedTableBaseTestSegmentBasePropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let seg0 = SegmentedTableBaseSegmentBase::at(0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"seg0.number()".as_ptr(), &0, &seg0.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"seg0.offset()".as_ptr(), &0, &seg0.offset());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let seg1 = SegmentedTableBaseSegmentBase::at(SegmentedTableBase::SEGMENT_SIZE as u32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"1u".as_ptr(), c"seg1.number()".as_ptr(), &1, &seg1.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"TestSegmentedTable::kSegmentSize".as_ptr(),
                c"seg1.offset()".as_ptr(),
                SEGMENT_SIZE_STATIC.p(),
                &seg1.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let seg3 = SegmentedTableBaseSegmentBase::at((3 * SegmentedTableBase::SEGMENT_SIZE) as u32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(&raw mut gtest_ar, c"3u".as_ptr(), c"seg3.number()".as_ptr(), &3, &seg3.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"3 * TestSegmentedTable::kSegmentSize".as_ptr(),
                c"seg3.offset()".as_ptr(),
                &(3 * SegmentedTableBase::SEGMENT_SIZE),
                &seg3.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase>(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg0".as_ptr(),
                &raw const seg0,
                &raw const seg0,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_segment_base(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg1".as_ptr(),
                &raw const seg0,
                &raw const seg1,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_segment_base(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg1".as_ptr(),
                &raw const seg0,
                &raw const seg1,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        72,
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
                    assertion_result: AssertionResult::from_bool(seg1.lt(seg0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        73,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"seg1 < seg0".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(seg0.lt(seg0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        74,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"seg0 < seg0".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SegmentBaseProperties".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 55)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 55), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 55), UniquePtrSegmentedTableBaseTestSegmentBasePropertiesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseTestSegmentBasePropertiesTest>, UniquePtrSegmentedTableBaseTestSegmentBasePropertiesTest>(TestFactoryImpl::<SegmentedTableBaseTestSegmentBasePropertiesTest>::new_segmented_table_base_test_segment_base_properties_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseTestSegmentBasePropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_SEGMENT_BASE_PROPERTIES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestSegmentBasePropertiesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestSegmentBasePropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_SEGMENT_BASE_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestSegmentBasePropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestSegmentBasePropertiesTestVtable {
        destroy: SegmentedTableBaseTestSegmentBasePropertiesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestSegmentBasePropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestSegmentBasePropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestInitializationAndTearDownTest {
    pub base: Test,
}

impl SegmentedTableBaseTestInitializationAndTearDownTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SegmentedTableBase::is_initialized(
                        &raw const table.base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        79,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestSegmentedTable::BaseOffset()".as_ptr(),
                &0,
                &SegmentedTableBase::base_offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SegmentedTableBase::is_initialized(
                        &raw const table.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        84,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"table.base()".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &SegmentedTableBase::base(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SegmentedTableBase::tear_down(&raw mut table.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SegmentedTableBase::is_initialized(
                        &raw const table.base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        92,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
        // Can be re-initialized after TearDown.
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SegmentedTableBase::is_initialized(
                        &raw const table.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        96,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"table.base()".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &SegmentedTableBase::base(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SegmentedTableBase::tear_down(&raw mut table.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SegmentedTableBase::is_initialized(
                        &raw const table.base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        103,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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

pub static SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_initialization_and_tear_down_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InitializationAndTearDown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                77,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrSegmentedTableBaseTestInitializationAndTearDownTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SegmentedTableBaseTestInitializationAndTearDownTest>,
                    UniquePtrSegmentedTableBaseTestInitializationAndTearDownTest,
                >(TestFactoryImpl::<
                    SegmentedTableBaseTestInitializationAndTearDownTest,
                >::new_segmented_table_base_test_initialization_and_tear_down_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTestInitializationAndTearDownTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestInitializationAndTearDownTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseTestInitializationAndTearDownTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_INITIALIZATION_AND_TEAR_DOWN_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestInitializationAndTearDownTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestInitializationAndTearDownTestVtable {
        destroy: SegmentedTableBaseTestInitializationAndTearDownTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestInitializationAndTearDownTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestInitializationAndTearDownTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    pub base: Test,
}

impl SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
        let mut segment_opt = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(segment_opt.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        112,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment_opt.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let segment = *OptionalSegmentBase::deref_mut(&raw mut segment_opt);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"segment.offset()".as_ptr(),
                c"segment.number() * TestSegmentedTable::kSegmentSize".as_ptr(),
                &segment.offset(),
                &(segment.number() as usize * SegmentedTableBase::SEGMENT_SIZE),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_u32(
                &raw mut gtest_ar,
                c"segment.offset()".as_ptr(),
                c"kReservationSize".as_ptr(),
                &segment.offset(),
                &raw const reservation_size,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let base_addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(segment.offset() as usize);
        write_memory(base_addr, 0xAA);
        write_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2), 0xBB);
        write_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE).wrapping_sub(1), 0xCC);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xAA".as_ptr(),
                c"ReadMemory(base_addr)".as_ptr(),
                &0xAA,
                &read_memory(base_addr),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xBB".as_ptr(),
                c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize / 2)".as_ptr(),
                &0xBB,
                &read_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2)),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0xCC".as_ptr(),
                c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize - 1)".as_ptr(),
                &0xCC,
                &read_memory(base_addr.wrapping_add(SegmentedTableBase::SEGMENT_SIZE).wrapping_sub(1)),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SegmentedTableBase::free_table_segment(&raw mut table.base, segment);
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_allocate_and_free_segment_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocateAndFreeSegment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 106)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 106), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 106), UniquePtrSegmentedTableBaseTestAllocateAndFreeSegmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseTestAllocateAndFreeSegmentTest>, UniquePtrSegmentedTableBaseTestAllocateAndFreeSegmentTest>(TestFactoryImpl::<SegmentedTableBaseTestAllocateAndFreeSegmentTest>::new_segmented_table_base_test_allocate_and_free_segment_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseTestAllocateAndFreeSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestAllocateAndFreeSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_AND_FREE_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestAllocateAndFreeSegmentTestVtable {
        destroy: SegmentedTableBaseTestAllocateAndFreeSegmentTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestAllocateAndFreeSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestAllocateAndFreeSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    pub base: Test,
}

impl SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let num_segments: usize = 4;
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
        rt::scoped!(vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>, segments = vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::new());
        for _ in 0..num_segments {
            let mut seg = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(seg.base.base.base.base.base.has_value()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                            142,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"seg.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::push_back_copy(
                &raw mut segments,
                *OptionalSegmentBase::deref_mut(&raw mut seg),
            );
        }
        rt::object!(numbers = SetU32Allocator::construct());
        for s in rt::each(
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::begin_mut(
                &raw mut segments,
            )
            .__i,
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::end_mut(
                &raw mut segments,
            )
            .__i,
        ) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            SetU32Allocator::insert_u32(numbers, &mut (*s).number()).second
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                            148,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"numbers.insert(s.number()).second".as_ptr(),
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
            let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add((*s).offset() as usize);
            write_memory(addr, (*s).number() as u8);
        }
        for s in rt::each(
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::begin_mut(
                &raw mut segments,
            )
            .__i,
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::end_mut(
                &raw mut segments,
            )
            .__i,
        ) {
            let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add((*s).offset() as usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"static_cast<uint8_t>(s.number())".as_ptr(),
                    c"ReadMemory(addr)".as_ptr(),
                    &((*s).number() as u8),
                    &read_memory(addr),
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
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // On 64-bit with a fixed contiguous subspace, the reservation is full.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        SegmentedTableBase::try_allocate_segment(&raw mut table.base)
                            .base
                            .base
                            .base
                            .base
                            .base
                            .has_value()
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        160,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.TryAllocateSegment().has_value()".as_ptr(),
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
        // Free one segment and reallocate into the newly available slot.
        SegmentedTableBase::free_table_segment(
            &raw mut table.base,
            *vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::index_mut(
                &raw mut segments,
                0,
            ),
        );
        let mut new_seg = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(new_seg.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        164,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_seg.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SegmentedTableBaseSegmentBase, SegmentedTableBaseSegmentBase>(
                &raw mut gtest_ar,
                c"segments[0]".as_ptr(),
                c"*new_seg".as_ptr(),
                vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::index_mut(
                    &raw mut segments,
                    0,
                ),
                OptionalSegmentBase::deref_mut(&raw mut new_seg),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for s in rt::each(
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::begin_mut(
                &raw mut segments,
            )
            .__i,
            vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::end_mut(
                &raw mut segments,
            )
            .__i,
        ) {
            SegmentedTableBase::free_table_segment(&raw mut table.base, *s);
        }
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_allocate_multiple_segments_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocateMultipleSegments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 132)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 132), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 132), UniquePtrSegmentedTableBaseTestAllocateMultipleSegmentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseTestAllocateMultipleSegmentsTest>, UniquePtrSegmentedTableBaseTestAllocateMultipleSegmentsTest>(TestFactoryImpl::<SegmentedTableBaseTestAllocateMultipleSegmentsTest>::new_segmented_table_base_test_allocate_multiple_segments_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseTestAllocateMultipleSegmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestAllocateMultipleSegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_ALLOCATE_MULTIPLE_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestAllocateMultipleSegmentsTestVtable {
        destroy: SegmentedTableBaseTestAllocateMultipleSegmentsTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestAllocateMultipleSegmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestAllocateMultipleSegmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestReadOnlySegmentsTest {
    pub base: Test,
}

impl SegmentedTableBaseTestReadOnlySegmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let num_read_only_segments: usize = 2;
        let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
        let reservation_size: usize = 6 * SegmentedTableBase::SEGMENT_SIZE;
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, read_only_size, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &0,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let ro_seg0 = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ro_seg0.number()".as_ptr(),
                &0,
                &ro_seg0.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ro_seg0.offset()".as_ptr(),
                &0,
                &ro_seg0.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &1,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let ro_seg1 = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"ro_seg1.number()".as_ptr(),
                &1,
                &ro_seg1.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"TestSegmentedTable::kSegmentSize".as_ptr(),
                c"ro_seg1.offset()".as_ptr(),
                SEGMENT_SIZE_STATIC.p(),
                &ro_seg1.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &2,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"table.ResetReadOnlySegments()".as_ptr(),
                &2,
                &SegmentedTableBase::reset_read_only_segments(&raw mut table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &0,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let ro_seg_again = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ro_seg_again.number()".as_ptr(),
                &0,
                &ro_seg_again.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &1,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Regular segment allocation must not overlap with read-only segments.
        let mut normal_seg = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(normal_seg.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/sandbox/segmented-table-unittest.cc"),
                        207,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"normal_seg.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_u32_usize(
                &raw mut gtest_ar,
                c"normal_seg->number()".as_ptr(),
                c"kNumReadOnlySegments".as_ptr(),
                &(*OptionalSegmentBase::arrow_mut_2(&raw mut normal_seg)).number(),
                &raw const num_read_only_segments,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_u32_usize(
                &raw mut gtest_ar,
                c"normal_seg->offset()".as_ptr(),
                c"kReadOnlySize".as_ptr(),
                &(*OptionalSegmentBase::arrow_mut_2(&raw mut normal_seg)).offset(),
                &raw const read_only_size,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SegmentedTableBase::free_table_segment(
            &raw mut table.base,
            *OptionalSegmentBase::deref_mut(&raw mut normal_seg),
        );
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_read_only_segments_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadOnlySegments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 178)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 178), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 178), UniquePtrSegmentedTableBaseTestReadOnlySegmentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseTestReadOnlySegmentsTest>, UniquePtrSegmentedTableBaseTestReadOnlySegmentsTest>(TestFactoryImpl::<SegmentedTableBaseTestReadOnlySegmentsTest>::new_segmented_table_base_test_read_only_segments_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseTestReadOnlySegmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestReadOnlySegmentsTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest),
    pub setup: unsafe fn(*mut SegmentedTableBaseTestReadOnlySegmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_READ_ONLY_SEGMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestReadOnlySegmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestReadOnlySegmentsTestVtable {
        destroy: SegmentedTableBaseTestReadOnlySegmentsTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestReadOnlySegmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestReadOnlySegmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    pub base: Test,
}

impl SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
        let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
        let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
        SegmentedTableBase::initialize(&raw mut table.base, reservation_size, read_only_size, false);
        let ro_seg = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
        let ro_addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(ro_seg.offset() as usize);
        {
            let _scope = rt::scoped(UnsealReadOnlySegmentScope::new(&raw mut table as *mut SegmentedTableBase));
            write_memory(ro_addr, 0x42);
            write_memory(ro_addr.wrapping_add(100), 0x43);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0x42".as_ptr(),
                    c"ReadMemory(ro_addr)".as_ptr(),
                    &0x42,
                    &read_memory(ro_addr),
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
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            228,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, u8>(
                    &raw mut gtest_ar,
                    c"0x43".as_ptr(),
                    c"ReadMemory(ro_addr + 100)".as_ptr(),
                    &0x43,
                    &read_memory(ro_addr.wrapping_add(100)),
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
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            229,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // After sealing, reads still return the previously written values.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0x42".as_ptr(),
                c"ReadMemory(ro_addr)".as_ptr(),
                &0x42,
                &read_memory(ro_addr),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"0x43".as_ptr(),
                c"ReadMemory(ro_addr + 100)".as_ptr(),
                &0x43,
                &read_memory(ro_addr.wrapping_add(100)),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_test_unseal_read_only_segments_scope_test_test_info() {
    *SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"UnsealReadOnlySegmentsScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                213,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrSegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest>,
                    UniquePtrSegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest,
                >(TestFactoryImpl::<
                    SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest,
                >::new_segmented_table_base_test_unseal_read_only_segments_scope_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_TEST_UNSEAL_READ_ONLY_SEGMENTS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTestVtable {
        destroy: SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseTestUnsealReadOnlySegmentsScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests that accessing freed segment memory immediately crashes.
/// This is critical for sandbox security: freed table segments must be rendered
/// inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 250, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 253, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); WriteMemory(addr, 0x43); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 257, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut segment = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    segment.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    250,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*OptionalSegmentBase::arrow_mut_2(&raw mut segment)).offset() as usize,
                                    );
                                    write_memory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &read_memory(addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    253,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::free_table_segment(
                                        &raw mut table.base,
                                        *OptionalSegmentBase::deref_mut(&raw mut segment),
                                    );
                                    write_memory(addr, 0x43);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        257,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_to_freed_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteToFreedSegmentCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 242)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 242), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 242), UniquePtrSegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest>, UniquePtrSegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest>::new_segmented_table_base_death_test_write_to_freed_segment_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_VTABLE);
        // Tests that accessing freed segment memory immediately crashes.
        // This is critical for sandbox security: freed table segments must be rendered
        // inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_FREED_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestWriteToFreedSegmentCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 268, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 271, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 275, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut segment = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    segment.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    268,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*OptionalSegmentBase::arrow_mut_2(&raw mut segment)).offset() as usize,
                                    );
                                    write_memory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &read_memory(addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    271,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::free_table_segment(
                                        &raw mut table.base,
                                        *OptionalSegmentBase::deref_mut(&raw mut segment),
                                    );
                                    read_memory(addr);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        275,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadFromFreedSegmentCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 260)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 260), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 260), UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest>, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestReadFromFreedSegmentCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 286, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize - 1; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 290, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 294, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut segment = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    segment.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    286,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(
                                            (*OptionalSegmentBase::arrow_mut_2(&raw mut segment)).offset() as usize
                                        )
                                        .wrapping_add(SegmentedTableBase::SEGMENT_SIZE)
                                        .wrapping_sub(1);
                                    write_memory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &read_memory(addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    290,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::free_table_segment(
                                        &raw mut table.base,
                                        *OptionalSegmentBase::deref_mut(&raw mut segment),
                                    );
                                    read_memory(addr);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        294,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_at_end_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadFromFreedSegmentAtEndCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 278)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 278), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 278), UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest>, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_at_end_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_AT_END_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestReadFromFreedSegmentAtEndCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 305, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize / 2; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 309, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 313, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut segment = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    segment.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    305,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(
                                            (*OptionalSegmentBase::arrow_mut_2(&raw mut segment)).offset() as usize
                                        )
                                        .wrapping_add(SegmentedTableBase::SEGMENT_SIZE / 2);
                                    write_memory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &read_memory(addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    309,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::free_table_segment(
                                        &raw mut table.base,
                                        *OptionalSegmentBase::deref_mut(&raw mut segment),
                                    );
                                    read_memory(addr);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        313,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_read_from_freed_segment_in_middle_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadFromFreedSegmentInMiddleCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 297)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 297), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 297), UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest>, UniquePtrSegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest>::new_segmented_table_base_death_test_read_from_freed_segment_in_middle_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_READ_FROM_FREED_SEGMENT_IN_MIDDLE_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestReadFromFreedSegmentInMiddleCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Free seg1.
                // Accessing seg2 still works normally.
                // Accessing seg1 must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg1 = table.TryAllocateSegment(); auto seg2 = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg1.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 326, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg1.has_value()\", \"false\", \"true\")) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg2.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 327, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg2.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr1 = table.base() + seg1->offset(); Address addr2 = table.base() + seg2->offset(); WriteMemory(addr1, 0x11); WriteMemory(addr2, 0x22); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x11\", \"ReadMemory(addr1)\", 0x11, ReadMemory(addr1)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 332, gtest_ar.failure_message()) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 333, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*seg1); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 339, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(addr2, 0x33); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x33\", \"ReadMemory(addr2)\", 0x33, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 341, gtest_ar.failure_message()) = ::testing::Message(); ReadMemory(addr1); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 346, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut seg1 = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    let mut seg2 = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    seg1.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    326,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg1.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    seg2.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    327,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg2.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    let addr1 = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*OptionalSegmentBase::arrow_mut_2(&raw mut seg1)).offset() as usize,
                                    );
                                    let addr2 = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*OptionalSegmentBase::arrow_mut_2(&raw mut seg2)).offset() as usize,
                                    );
                                    write_memory(addr1, 0x11);
                                    write_memory(addr2, 0x22);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x11".as_ptr(),
                                            c"ReadMemory(addr1)".as_ptr(),
                                            &0x11,
                                            &read_memory(addr1),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    332,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x22".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x22,
                                            &read_memory(addr2),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    333,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::free_table_segment(
                                        &raw mut table.base,
                                        *OptionalSegmentBase::deref_mut(&raw mut seg1),
                                    );
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x22".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x22,
                                            &read_memory(addr2),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    339,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    write_memory(addr2, 0x33);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x33".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x33,
                                            &read_memory(addr2),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    341,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    read_memory(addr1);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        346,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_access_freed_segment_with_other_active_segments_crashes_test_test_info()
 {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccessFreedSegmentWithOtherActiveSegmentsCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 317)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 317), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 317), UniquePtrSegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest>, UniquePtrSegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest>::new_segmented_table_base_death_test_access_freed_segment_with_other_active_segments_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(
            SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_FREED_SEGMENT_WITH_OTHER_ACTIVE_SEGMENTS_CRASHES_TEST_VTABLE:
    rt::Const<(rt::VTable<SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTestVtable {
            destroy: SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest::destroy,
            delete: |p0| unsafe {
                SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SegmentedTableBaseDeathTestAccessFreedSegmentWithOtherActiveSegmentsCrashesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ Address addr = kNullAddress; { TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 361, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg.has_value()\", \"false\", \"true\")) = ::testing::Message(); addr = table.base() + seg->offset(); WriteMemory(addr, 0x42); table.TearDown(); } ReadMemory(addr); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 368, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                let addr: usize;
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(&raw mut table.base, reservation_size, 0, false);
                                    let mut seg = SegmentedTableBase::try_allocate_segment(&raw mut table.base);
                                    {
                                        rt::scoped!(
                                            AssertionResultExpectation,
                                            gtest_are_ = AssertionResultExpectation {
                                                assertion_result: AssertionResult::from_bool(
                                                    seg.base.base.base.base.base.has_value()
                                                ),
                                                expected_result: true
                                            }
                                        );
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t, Message);
                                                rt::temp!(t_2, string);
                                                rt::temp!(t_3, AssertHelper);
                                                Message::construct(t.p());
                                                let a = t.live() as *const Message;
                                                AssertHelper::construct_string_view(
                                                    t_3.p(),
                                                    TestPartResultType::FatalFailure,
                                                    string_view::of(
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc",
                                                    ),
                                                    361,
                                                    string::to_string_view({
                                                        get_bool_assertion_failure_message(
                                                            t_2.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_2.live()
                                                    }),
                                                );
                                                AssertHelper::assign(t_3.live(), a);
                                            }
                                            return;
                                        }
                                    }
                                    addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*OptionalSegmentBase::arrow_mut_2(&raw mut seg)).offset() as usize,
                                    );
                                    write_memory(addr, 0x42);
                                    SegmentedTableBase::tear_down(&raw mut table.base);
                                }
                                read_memory(addr);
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        368,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_access_after_tear_down_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AccessAfterTearDownCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 351)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 351), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 351), UniquePtrSegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest>, UniquePtrSegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest>::new_segmented_table_base_death_test_access_after_tear_down_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest),
    pub setup:
        unsafe fn(*mut SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ACCESS_AFTER_TEAR_DOWN_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestAccessAfterTearDownCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Read is allowed on sealed segment.
                // Write to sealed segment must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); ReadMemory(ro_addr); WriteMemory(ro_addr, 0x42); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 386, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(
                                        &raw mut table.base,
                                        reservation_size,
                                        read_only_size,
                                        false,
                                    );
                                    let ro_seg = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
                                    let ro_addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(ro_seg.offset() as usize);
                                    read_memory(ro_addr);
                                    write_memory(ro_addr, 0x42);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        386,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_to_sealed_read_only_segment_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteToSealedReadOnlySegmentCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 371)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 371), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 371), UniquePtrSegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest>, UniquePtrSegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest>::new_segmented_table_base_death_test_write_to_sealed_read_only_segment_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_TO_SEALED_READ_ONLY_SEGMENT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestWriteToSealedReadOnlySegmentCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // After scope exit, reading still works.
                // But writing now must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); { TestSegmentedTable::UnsealReadOnlySegmentScope unseal_scope(&table); WriteMemory(ro_addr, 0x55); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 402, gtest_ar.failure_message()) = ::testing::Message(); } switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 405, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(ro_addr, 0x66); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 409, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    let read_only_size: usize = 2 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(
                                        &raw mut table.base,
                                        reservation_size,
                                        read_only_size,
                                        false,
                                    );
                                    let ro_seg = SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
                                    let ro_addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(ro_seg.offset() as usize);
                                    {
                                        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(
                                            &raw mut table as *mut SegmentedTableBase,
                                        ));
                                        write_memory(ro_addr, 0x55);
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, u8>(
                                                &raw mut gtest_ar,
                                                c"0x55".as_ptr(),
                                                c"ReadMemory(ro_addr)".as_ptr(),
                                                &0x55,
                                                &read_memory(ro_addr),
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
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                            .as_ptr(),
                                                        402,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::compare::<i32, u8>(
                                            &raw mut gtest_ar,
                                            c"0x55".as_ptr(),
                                            c"ReadMemory(ro_addr)".as_ptr(),
                                            &0x55,
                                            &read_memory(ro_addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    405,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::assign(t_2.live(), a);
                                            }
                                        }
                                    }
                                    write_memory(ro_addr, 0x66);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        409,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_write_after_unseal_scope_exit_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteAfterUnsealScopeExitCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 389)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 389), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 389), UniquePtrSegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest>, UniquePtrSegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest>::new_segmented_table_base_death_test_write_after_unseal_scope_exit_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_WRITE_AFTER_UNSEAL_SCOPE_EXIT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestWriteAfterUnsealScopeExitCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    pub base: Test,
}

impl SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                // Second allocation exceeds kReadOnlySize (1 segment), must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 1 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); table.AllocateReadOnlySegment(); table.AllocateReadOnlySegment(); }".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 424, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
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
                                {
                                    rt::scoped!(TestSegmentedTable, table = TestSegmentedTable::new());
                                    let reservation_size: usize = 4 * SegmentedTableBase::SEGMENT_SIZE;
                                    let read_only_size: usize = 1 * SegmentedTableBase::SEGMENT_SIZE;
                                    SegmentedTableBase::initialize(
                                        &raw mut table.base,
                                        reservation_size,
                                        read_only_size,
                                        false,
                                    );
                                    SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
                                    SegmentedTableBase::allocate_read_only_segment(&raw mut table.base);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        424,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_segmented_table_base_death_test_allocate_read_only_segment_beyond_limit_crashes_test_test_info() {
    *SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocateReadOnlySegmentBeyondLimitCrashes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 412)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 412), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 412), UniquePtrSegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest>, UniquePtrSegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest>(TestFactoryImpl::<SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest>::new_segmented_table_base_death_test_allocate_read_only_segment_beyond_limit_crashes_test())).0) as *mut TestFactoryBase)
    };
}

impl SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub set_up: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub tear_down: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub test_body: unsafe fn(*mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest),
    pub setup: unsafe fn(
        *mut SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEGMENTED_TABLE_BASE_DEATH_TEST_ALLOCATE_READ_ONLY_SEGMENT_BEYOND_LIMIT_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTestVtable {
        destroy: SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest::destroy,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SegmentedTableBaseDeathTestAllocateReadOnlySegmentBeyondLimitCrashesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
