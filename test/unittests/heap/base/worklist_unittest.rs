// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/worklist-unittest.cc

use crate::lib::memory::{
    UniquePtrFn, UniquePtrWorkListTestClearTest, UniquePtrWorkListTestCreateEmptyTest,
    UniquePtrWorkListTestFlushToGlobalPopSegmentTest, UniquePtrWorkListTestFlushToGlobalPushSegmentTest,
    UniquePtrWorkListTestGlobalUpdateNullTest, UniquePtrWorkListTestGlobalUpdateTest,
    UniquePtrWorkListTestLocalClearTest, UniquePtrWorkListTestLocalPushPopTest,
    UniquePtrWorkListTestLocalPushStaysPrivateTest, UniquePtrWorkListTestMergeGlobalPoolTest,
    UniquePtrWorkListTestMultipleSegmentsStolenTest, UniquePtrWorkListTestSegmentClearTest,
    UniquePtrWorkListTestSegmentCreateTest, UniquePtrWorkListTestSegmentIsEmptyTest,
    UniquePtrWorkListTestSegmentIsFullTest, UniquePtrWorkListTestSegmentPushPopTest,
    UniquePtrWorkListTestSegmentPushTest, UniquePtrWorkListTestSegmentUpdateFalseTest,
    UniquePtrWorkListTestSegmentUpdateTest, UniquePtrWorkListTestSingleSegmentStealTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::heap::base::worklist::{SegmentBase, TestWorklist, WorklistLocal, WorklistSegment};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_some_object;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SomeObject {
    pub _empty: u8,
}

pub const MIN_SEGMENT_SIZE: usize = 64;

pub unsafe fn create_temporary_segment(min_segment_size: usize) -> UniquePtrFn {
    UniquePtrFn::with_p_move(
        WorklistSegment::<*mut SomeObject, 64>::create(min_segment_size as u16),
        Some(|s: *mut WorklistSegment<*mut SomeObject, 64>| {
            WorklistSegment::<*mut SomeObject, 64>::delete(s);
        }),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentCreateTest {
    pub base: Test,
}

impl WorkListTestSegmentCreateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        26,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.arrow_worklist_segment()).base.size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_full()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        28,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                24,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrWorkListTestSegmentCreateTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentCreateTest>,
                    UniquePtrWorkListTestSegmentCreateTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentCreateTest>::new_work_list_test_segment_create_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentCreateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentCreateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentCreateTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentCreateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_CREATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentCreateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentCreateTestVtable {
            destroy: WorkListTestSegmentCreateTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentCreateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentCreateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushTest {
    pub base: Test,
}

impl WorkListTestSegmentPushTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.arrow_worklist_segment()).base.size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WorklistSegment::<*mut SomeObject, 64>::push(
            segment.arrow_worklist_segment(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &1,
                &(*segment.arrow_worklist_segment()).base.size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_push_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_PUSH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentPush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                31,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrWorkListTestSegmentPushTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentPushTest>,
                    UniquePtrWorkListTestSegmentPushTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentPushTest>::new_work_list_test_segment_push_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentPushTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentPushTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentPushTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentPushTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentPushTestVtable {
            destroy: WorkListTestSegmentPushTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentPushTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentPushTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushPopTest {
    pub base: Test,
}

impl WorkListTestSegmentPushPopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        WorklistSegment::<*mut SomeObject, 64>::push(
            segment.arrow_worklist_segment(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &1,
                &(*segment.arrow_worklist_segment()).base.size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut dummy = rt::room!(SomeObject);
        let mut object = &raw mut dummy;
        WorklistSegment::<*mut SomeObject, 64>::pop(segment.arrow_worklist_segment(), &raw mut object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.arrow_worklist_segment()).base.size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<SomeObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"object".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                object,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_push_pop_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                38,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrWorkListTestSegmentPushPopTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentPushPopTest>,
                    UniquePtrWorkListTestSegmentPushPopTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentPushPopTest>::new_work_list_test_segment_push_pop_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentPushPopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentPushPopTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentPushPopTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentPushPopTestVtable {
            destroy: WorkListTestSegmentPushPopTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentPushPopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentPushPopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsEmptyTest {
    pub base: Test,
}

impl WorkListTestSegmentIsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        51,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        WorklistSegment::<*mut SomeObject, 64>::push(
            segment.arrow_worklist_segment(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        53,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_is_empty_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                49,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrWorkListTestSegmentIsEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentIsEmptyTest>,
                    UniquePtrWorkListTestSegmentIsEmptyTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentIsEmptyTest>::new_work_list_test_segment_is_empty_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentIsEmptyTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_IS_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentIsEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentIsEmptyTestVtable {
            destroy: WorkListTestSegmentIsEmptyTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentIsEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentIsEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsFullTest {
    pub base: Test,
}

impl WorkListTestSegmentIsFullTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_full()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        58,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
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
        let mut i: usize = 0;
        while i < (*segment.arrow_worklist_segment()).base.capacity() {
            WorklistSegment::<*mut SomeObject, 64>::push(
                segment.arrow_worklist_segment(),
                std::ptr::null_mut::<SomeObject>(),
            );
            i += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_full()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        62,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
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

pub static WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_is_full_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentIsFull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                56,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                56,
            ),
            UniquePtrWorkListTestSegmentIsFullTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentIsFullTest>,
                    UniquePtrWorkListTestSegmentIsFullTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentIsFullTest>::new_work_list_test_segment_is_full_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentIsFullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentIsFullTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentIsFullTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentIsFullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_IS_FULL_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentIsFullTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentIsFullTestVtable {
            destroy: WorkListTestSegmentIsFullTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentIsFullTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentIsFullTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentClearTest {
    pub base: Test,
}

impl WorkListTestSegmentClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        WorklistSegment::<*mut SomeObject, 64>::push(
            segment.arrow_worklist_segment(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        68,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        SegmentBase::clear(segment.arrow_worklist_segment() as *mut SegmentBase);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        70,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        let mut i: usize = 0;
        while i < (*segment.arrow_worklist_segment()).base.capacity() {
            WorklistSegment::<*mut SomeObject, 64>::push(
                segment.arrow_worklist_segment(),
                std::ptr::null_mut::<SomeObject>(),
            );
            i += 1;
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_clear_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_CLEAR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                65,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrWorkListTestSegmentClearTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentClearTest>,
                    UniquePtrWorkListTestSegmentClearTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentClearTest>::new_work_list_test_segment_clear_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentClearTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentClearTestVtable {
            destroy: WorkListTestSegmentClearTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateFalseTest {
    pub base: Test,
}

impl WorkListTestSegmentUpdateFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        WorklistSegment::<*mut SomeObject, 64>::push(segment.arrow_worklist_segment(), object);
        WorklistSegment::<*mut SomeObject, 64>::update(
            segment.arrow_worklist_segment(),
            |object: *mut SomeObject, out: *mut *mut SomeObject| -> bool { false },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*segment.arrow_worklist_segment()).base.is_empty()),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        82,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_update_false_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentUpdateFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                76,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrWorkListTestSegmentUpdateFalseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentUpdateFalseTest>,
                    UniquePtrWorkListTestSegmentUpdateFalseTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentUpdateFalseTest>::new_work_list_test_segment_update_false_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentUpdateFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateFalseTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentUpdateFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestSegmentUpdateFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestSegmentUpdateFalseTestVtable {
        destroy: WorkListTestSegmentUpdateFalseTest::destroy,
        delete: |p0| unsafe {
            WorkListTestSegmentUpdateFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestSegmentUpdateFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateTest {
    pub base: Test,
}

impl WorkListTestSegmentUpdateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrFn, segment = create_temporary_segment(MIN_SEGMENT_SIZE));
        let mut object_a = std::ptr::null_mut::<SomeObject>();
        object_a = &raw mut object_a as *mut SomeObject;
        let mut object_b = std::ptr::null_mut::<SomeObject>();
        object_b = &raw mut object_b as *mut SomeObject;
        WorklistSegment::<*mut SomeObject, 64>::push(segment.arrow_worklist_segment(), object_a);
        WorklistSegment::<*mut SomeObject, 64>::update_2(
            segment.arrow_worklist_segment(),
            move |object: *mut SomeObject, out: *mut *mut SomeObject| -> bool {
                *out = object_b;
                true
            },
        );
        let mut object = std::ptr::null_mut::<SomeObject>();
        WorklistSegment::<*mut SomeObject, 64>::pop(segment.arrow_worklist_segment(), &raw mut object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                &raw mut gtest_ar,
                c"object".as_ptr(),
                c"objectB".as_ptr(),
                &raw const object,
                &raw const object_b,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_segment_update_test_test_info() {
    *WORK_LIST_TEST_SEGMENT_UPDATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SegmentUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                85,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrWorkListTestSegmentUpdateTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSegmentUpdateTest>,
                    UniquePtrWorkListTestSegmentUpdateTest,
                >(
                    TestFactoryImpl::<WorkListTestSegmentUpdateTest>::new_work_list_test_segment_update_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSegmentUpdateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSegmentUpdateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub delete: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub set_up: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub tear_down: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub test_body: unsafe fn(*mut WorkListTestSegmentUpdateTest),
    pub setup: unsafe fn(*mut WorkListTestSegmentUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SEGMENT_UPDATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestSegmentUpdateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestSegmentUpdateTestVtable {
            destroy: WorkListTestSegmentUpdateTest::destroy,
            delete: |p0| unsafe {
                WorkListTestSegmentUpdateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestSegmentUpdateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestCreateEmptyTest {
    pub base: Test,
}

impl WorkListTestCreateEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        104,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        105,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_CREATE_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_create_empty_test_test_info() {
    *WORK_LIST_TEST_CREATE_EMPTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CreateEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                101,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrWorkListTestCreateEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestCreateEmptyTest>,
                    UniquePtrWorkListTestCreateEmptyTest,
                >(
                    TestFactoryImpl::<WorkListTestCreateEmptyTest>::new_work_list_test_create_empty_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestCreateEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestCreateEmptyTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub delete: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub set_up: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub tear_down: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub test_body: unsafe fn(*mut WorkListTestCreateEmptyTest),
    pub setup: unsafe fn(*mut WorkListTestCreateEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_CREATE_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestCreateEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestCreateEmptyTestVtable {
            destroy: WorkListTestCreateEmptyTest::destroy,
            delete: |p0| unsafe {
                WorkListTestCreateEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestCreateEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushPopTest {
    pub base: Test,
}

impl WorkListTestLocalPushPopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, &raw mut dummy);
        expect_false_2!(
            WorklistLocal::<*mut SomeObject, 64>::is_local_empty(&raw const worklist_local),
            c"../../test/unittests/heap/base/worklist-unittest.cc",
            c"worklist_local.IsLocalEmpty()"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local,
                        &raw mut retrieved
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        115,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.Pop(&retrieved)".as_ptr(),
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
            EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                &raw mut gtest_ar,
                c"&dummy".as_ptr(),
                c"retrieved".as_ptr(),
                &&raw mut dummy,
                &raw const retrieved,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_push_pop_test_test_info() {
    *WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LocalPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                108,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrWorkListTestLocalPushPopTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestLocalPushPopTest>,
                    UniquePtrWorkListTestLocalPushPopTest,
                >(
                    TestFactoryImpl::<WorkListTestLocalPushPopTest>::new_work_list_test_local_push_pop_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestLocalPushPopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushPopTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub delete: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalPushPopTest),
    pub setup: unsafe fn(*mut WorkListTestLocalPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestLocalPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestLocalPushPopTestVtable {
            destroy: WorkListTestLocalPushPopTest::destroy,
            delete: |p0| unsafe {
                WorkListTestLocalPushPopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestLocalPushPopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushStaysPrivateTest {
    pub base: Test,
}

impl WorkListTestLocalPushStaysPrivateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local2 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        125,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local1, &raw mut dummy);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        128,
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
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local2,
                        &raw mut retrieved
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local2.Pop(&retrieved)".as_ptr(),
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
            EqHelper::compare_mutrtcvoid::<SomeObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"retrieved".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                retrieved,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        130,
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
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local1,
                        &raw mut retrieved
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        131,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&retrieved)".as_ptr(),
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
            EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                &raw mut gtest_ar,
                c"&dummy".as_ptr(),
                c"retrieved".as_ptr(),
                &&raw mut dummy,
                &raw const retrieved,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        132,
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
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_push_stays_private_test_test_info() {
    *WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LocalPushStaysPrivate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 119)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 119), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 119), UniquePtrWorkListTestLocalPushStaysPrivateTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WorkListTestLocalPushStaysPrivateTest>, UniquePtrWorkListTestLocalPushStaysPrivateTest>(TestFactoryImpl::<WorkListTestLocalPushStaysPrivateTest>::new_work_list_test_local_push_stays_private_test())).0) as *mut TestFactoryBase)
    };
}

impl WorkListTestLocalPushStaysPrivateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalPushStaysPrivateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub delete: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest),
    pub setup: unsafe fn(*mut WorkListTestLocalPushStaysPrivateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_PUSH_STAYS_PRIVATE_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestLocalPushStaysPrivateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestLocalPushStaysPrivateTestVtable {
        destroy: WorkListTestLocalPushStaysPrivateTest::destroy,
        delete: |p0| unsafe {
            WorkListTestLocalPushStaysPrivateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestLocalPushStaysPrivateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalClearTest {
    pub base: Test,
}

impl WorkListTestLocalClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        // Check push segment:
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        142,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        144,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        WorklistLocal::<*mut SomeObject, 64>::clear(&raw mut worklist_local);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        146,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        // Check pop segment:
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        150,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        152,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        let mut retrieved = std::ptr::null_mut::<SomeObject>();
        WorklistLocal::<*mut SomeObject, 64>::pop(&raw mut worklist_local, &raw mut retrieved);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        155,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        WorklistLocal::<*mut SomeObject, 64>::clear(&raw mut worklist_local);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::is_local_empty(
                        &raw const worklist_local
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        157,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_LOCAL_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_local_clear_test_test_info() {
    *WORK_LIST_TEST_LOCAL_CLEAR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LocalClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                136,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrWorkListTestLocalClearTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestLocalClearTest>,
                    UniquePtrWorkListTestLocalClearTest,
                >(
                    TestFactoryImpl::<WorkListTestLocalClearTest>::new_work_list_test_local_clear_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestLocalClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestLocalClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestLocalClearTest),
    pub delete: unsafe fn(*mut WorkListTestLocalClearTest),
    pub set_up: unsafe fn(*mut WorkListTestLocalClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestLocalClearTest),
    pub test_body: unsafe fn(*mut WorkListTestLocalClearTest),
    pub setup: unsafe fn(*mut WorkListTestLocalClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_LOCAL_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestLocalClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestLocalClearTestVtable {
            destroy: WorkListTestLocalClearTest::destroy,
            delete: |p0| unsafe {
                WorkListTestLocalClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestLocalClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateNullTest {
    pub base: Test,
}

impl WorkListTestGlobalUpdateNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        }
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local);
        TestWorklist::update(worklist, |object: *mut SomeObject, out: *mut *mut SomeObject| -> bool { false });
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_global_update_null_test_test_info() {
    *WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GlobalUpdateNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                160,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                160,
            ),
            UniquePtrWorkListTestGlobalUpdateNullTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestGlobalUpdateNullTest>,
                    UniquePtrWorkListTestGlobalUpdateNullTest,
                >(
                    TestFactoryImpl::<WorkListTestGlobalUpdateNullTest>::new_work_list_test_global_update_null_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestGlobalUpdateNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateNullTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub delete: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub set_up: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub tear_down: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub test_body: unsafe fn(*mut WorkListTestGlobalUpdateNullTest),
    pub setup: unsafe fn(*mut WorkListTestGlobalUpdateNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestGlobalUpdateNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestGlobalUpdateNullTestVtable {
        destroy: WorkListTestGlobalUpdateNullTest::destroy,
        delete: |p0| unsafe {
            WorkListTestGlobalUpdateNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestGlobalUpdateNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateTest {
    pub base: Test,
}

impl WorkListTestGlobalUpdateTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object_a: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        object_a = &raw mut object_a as *mut SomeObject;
        let mut object_b: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        object_b = &raw mut object_b as *mut SomeObject;
        let mut object_c: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        object_c = &raw mut object_c as *mut SomeObject;
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object_a);
        }
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object_b);
        }
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object_a);
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local);
        TestWorklist::update_2(worklist, move |object: *mut SomeObject, out: *mut *mut SomeObject| -> bool {
            if object != object_a {
                *out = object_c;
                return true;
            }
            false
        });
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            let mut object = std::ptr::null_mut::<SomeObject>();
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local,
                            &raw mut object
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            201,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local.Pop(&object)".as_ptr(),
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
                EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                    &raw mut gtest_ar,
                    c"object".as_ptr(),
                    c"objectC".as_ptr(),
                    &raw const object,
                    &raw const object_c,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_global_update_test_test_info() {
    *WORK_LIST_TEST_GLOBAL_UPDATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GlobalUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                175,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrWorkListTestGlobalUpdateTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestGlobalUpdateTest>,
                    UniquePtrWorkListTestGlobalUpdateTest,
                >(
                    TestFactoryImpl::<WorkListTestGlobalUpdateTest>::new_work_list_test_global_update_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestGlobalUpdateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestGlobalUpdateTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub delete: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub set_up: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub tear_down: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub test_body: unsafe fn(*mut WorkListTestGlobalUpdateTest),
    pub setup: unsafe fn(*mut WorkListTestGlobalUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_GLOBAL_UPDATE_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestGlobalUpdateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestGlobalUpdateTestVtable {
            destroy: WorkListTestGlobalUpdateTest::destroy,
            delete: |p0| unsafe {
                WorkListTestGlobalUpdateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestGlobalUpdateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPushSegmentTest {
    pub base: Test,
}

impl WorkListTestFlushToGlobalPushSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local0 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        let mut object_a: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        object_a = &raw mut object_a as *mut SomeObject;
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local0, object_a);
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        215,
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
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local1,
                        &raw mut object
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        216,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&object)".as_ptr(),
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

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_flush_to_global_push_segment_test_test_info() {
    *WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlushToGlobalPushSegment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 206)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 206), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 206), UniquePtrWorkListTestFlushToGlobalPushSegmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WorkListTestFlushToGlobalPushSegmentTest>, UniquePtrWorkListTestFlushToGlobalPushSegmentTest>(TestFactoryImpl::<WorkListTestFlushToGlobalPushSegmentTest>::new_work_list_test_flush_to_global_push_segment_test())).0) as *mut TestFactoryBase)
    };
}

impl WorkListTestFlushToGlobalPushSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPushSegmentTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub delete: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub set_up: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub tear_down: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub test_body: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest),
    pub setup: unsafe fn(*mut WorkListTestFlushToGlobalPushSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_PUSH_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestFlushToGlobalPushSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestFlushToGlobalPushSegmentTestVtable {
        destroy: WorkListTestFlushToGlobalPushSegmentTest::destroy,
        delete: |p0| unsafe {
            WorkListTestFlushToGlobalPushSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestFlushToGlobalPushSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPopSegmentTest {
    pub base: Test,
}

impl WorkListTestFlushToGlobalPopSegmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local0 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        let mut object_a: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        object_a = &raw mut object_a as *mut SomeObject;
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local0, object_a);
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local0, object_a);
        WorklistLocal::<*mut SomeObject, 64>::pop(&raw mut worklist_local0, &raw mut object);
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        230,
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
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local1,
                        &raw mut object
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        231,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&object)".as_ptr(),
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

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_flush_to_global_pop_segment_test_test_info() {
    *WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FlushToGlobalPopSegment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 219)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 219), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 219), UniquePtrWorkListTestFlushToGlobalPopSegmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WorkListTestFlushToGlobalPopSegmentTest>, UniquePtrWorkListTestFlushToGlobalPopSegmentTest>(TestFactoryImpl::<WorkListTestFlushToGlobalPopSegmentTest>::new_work_list_test_flush_to_global_pop_segment_test())).0) as *mut TestFactoryBase)
    };
}

impl WorkListTestFlushToGlobalPopSegmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestFlushToGlobalPopSegmentTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub delete: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub set_up: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub tear_down: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub test_body: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest),
    pub setup: unsafe fn(*mut WorkListTestFlushToGlobalPopSegmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_FLUSH_TO_GLOBAL_POP_SEGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestFlushToGlobalPopSegmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestFlushToGlobalPopSegmentTestVtable {
        destroy: WorkListTestFlushToGlobalPopSegmentTest::destroy,
        delete: |p0| unsafe {
            WorkListTestFlushToGlobalPopSegmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestFlushToGlobalPopSegmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestClearTest {
    pub base: Test,
}

impl WorkListTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local, object);
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWorklist::clear(worklist);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        243,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_clear_test_test_info() {
    *WORK_LIST_TEST_CLEAR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                234,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrWorkListTestClearTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<WorkListTestClearTest>, UniquePtrWorkListTestClearTest>(
                    TestFactoryImpl::<WorkListTestClearTest>::new_work_list_test_clear_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_CLEAR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestClearTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestClearTest),
    pub delete: unsafe fn(*mut WorkListTestClearTest),
    pub set_up: unsafe fn(*mut WorkListTestClearTest),
    pub tear_down: unsafe fn(*mut WorkListTestClearTest),
    pub test_body: unsafe fn(*mut WorkListTestClearTest),
    pub setup: unsafe fn(*mut WorkListTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<WorkListTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTestClearTestVtable {
            destroy: WorkListTestClearTest::destroy,
            delete: |p0| unsafe {
                WorkListTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WorkListTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSingleSegmentStealTest {
    pub base: Test,
}

impl WorkListTestSingleSegmentStealTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local2 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local1, &raw mut dummy);
        }
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Stealing.
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local2,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            260,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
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
                EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                    &raw mut gtest_ar,
                    c"&dummy".as_ptr(),
                    c"retrieved".as_ptr(),
                    &&raw mut dummy,
                    &raw const retrieved,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            261,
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
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local1,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            262,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        264,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_single_segment_steal_test_test_info() {
    *WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SingleSegmentSteal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                247,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                247,
            ),
            UniquePtrWorkListTestSingleSegmentStealTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestSingleSegmentStealTest>,
                    UniquePtrWorkListTestSingleSegmentStealTest,
                >(
                    TestFactoryImpl::<WorkListTestSingleSegmentStealTest>::new_work_list_test_single_segment_steal_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestSingleSegmentStealTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestSingleSegmentStealTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub delete: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub set_up: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub tear_down: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub test_body: unsafe fn(*mut WorkListTestSingleSegmentStealTest),
    pub setup: unsafe fn(*mut WorkListTestSingleSegmentStealTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_SINGLE_SEGMENT_STEAL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestSingleSegmentStealTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestSingleSegmentStealTestVtable {
        destroy: WorkListTestSingleSegmentStealTest::destroy,
        delete: |p0| unsafe {
            WorkListTestSingleSegmentStealTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestSingleSegmentStealTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMultipleSegmentsStolenTest {
    pub base: Test,
}

impl WorkListTestMultipleSegmentsStolenTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local2 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local3 = WorklistLocal::<*mut SomeObject, 64>::new(worklist)
        );
        let mut dummy1 = rt::room!(SomeObject);
        let mut dummy2 = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local1, &raw mut dummy1);
        }
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local1);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local1, &raw mut dummy2);
        }
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &2,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Stealing.
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local2,
                        &raw mut retrieved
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        286,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local2.Pop(&retrieved)".as_ptr(),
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
        let expect_bag2 = retrieved;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                        &raw mut worklist_local3,
                        &raw mut retrieved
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        288,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local3.Pop(&retrieved)".as_ptr(),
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
        let expect_bag3 = retrieved;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_some_object(
                &raw mut gtest_ar,
                c"expect_bag2".as_ptr(),
                c"expect_bag3".as_ptr(),
                &raw const expect_bag2,
                &raw const expect_bag3,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        291,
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
                        expect_bag2 == &raw mut dummy1 || expect_bag2 == &raw mut dummy2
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        292,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expect_bag2 == &dummy1 || expect_bag2 == &dummy2".as_ptr(),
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
                        expect_bag3 == &raw mut dummy1 || expect_bag3 == &raw mut dummy2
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        293,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expect_bag3 == &dummy1 || expect_bag3 == &dummy2".as_ptr(),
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
        for _ in 1..TestWorklist::MIN_SEGMENT_SIZE as usize {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local2,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            295,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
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
                EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                    &raw mut gtest_ar,
                    c"expect_bag2".as_ptr(),
                    c"retrieved".as_ptr(),
                    &raw const expect_bag2,
                    &raw const retrieved,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            296,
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
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local1,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            297,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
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
        for _ in 1..TestWorklist::MIN_SEGMENT_SIZE as usize {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local3,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            300,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local3.Pop(&retrieved)".as_ptr(),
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
                EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                    &raw mut gtest_ar,
                    c"expect_bag3".as_ptr(),
                    c"retrieved".as_ptr(),
                    &raw const expect_bag3,
                    &raw const retrieved,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            301,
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
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local1,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            302,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        304,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_multiple_segments_stolen_test_test_info() {
    *WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MultipleSegmentsStolen".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 268)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 268), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(), 268), UniquePtrWorkListTestMultipleSegmentsStolenTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WorkListTestMultipleSegmentsStolenTest>, UniquePtrWorkListTestMultipleSegmentsStolenTest>(TestFactoryImpl::<WorkListTestMultipleSegmentsStolenTest>::new_work_list_test_multiple_segments_stolen_test())).0) as *mut TestFactoryBase)
    };
}

impl WorkListTestMultipleSegmentsStolenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMultipleSegmentsStolenTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub delete: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub set_up: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub tear_down: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub test_body: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest),
    pub setup: unsafe fn(*mut WorkListTestMultipleSegmentsStolenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_MULTIPLE_SEGMENTS_STOLEN_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestMultipleSegmentsStolenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestMultipleSegmentsStolenTestVtable {
        destroy: WorkListTestMultipleSegmentsStolenTest::destroy,
        delete: |p0| unsafe {
            WorkListTestMultipleSegmentsStolenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestMultipleSegmentsStolenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMergeGlobalPoolTest {
    pub base: Test,
}

impl WorkListTestMergeGlobalPoolTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(worklist1 = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local1 = WorklistLocal::<*mut SomeObject, 64>::new(worklist1)
        );
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            WorklistLocal::<*mut SomeObject, 64>::push(&raw mut worklist_local1, &raw mut dummy);
        }
        // One more push/pop to publish the full segment.
        WorklistLocal::<*mut SomeObject, 64>::publish(&raw mut worklist_local1);
        // Merging global pool into a new Worklist.
        rt::object!(worklist2 = TestWorklist::construct());
        rt::scoped!(
            WorklistLocal<*mut SomeObject, 64>,
            worklist_local2 = WorklistLocal::<*mut SomeObject, 64>::new(worklist2)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist2.Size()".as_ptr(),
                &0,
                &TestWorklist::size(worklist2),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWorklist::merge(worklist2, worklist1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist2.Size()".as_ptr(),
                &1,
                &TestWorklist::size(worklist2),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        321,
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
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist2)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        322,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist2.IsEmpty()".as_ptr(),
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
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        for _ in 0..TestWorklist::MIN_SEGMENT_SIZE as usize {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local2,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            325,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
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
                EqHelper::compare::<*mut SomeObject, *mut SomeObject>(
                    &raw mut gtest_ar,
                    c"&dummy".as_ptr(),
                    c"retrieved".as_ptr(),
                    &&raw mut dummy,
                    &raw const retrieved,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            326,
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
                        assertion_result: AssertionResult::from_bool(WorklistLocal::<*mut SomeObject, 64>::pop(
                            &raw mut worklist_local1,
                            &raw mut retrieved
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
                            string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                            327,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist1)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        329,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist1.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(TestWorklist::is_empty(worklist2)),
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
                        string_view::of(c"../../test/unittests/heap/base/worklist-unittest.cc"),
                        330,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist2.IsEmpty()".as_ptr(),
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

pub static WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_work_list_test_merge_global_pool_test_test_info() {
    *WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MergeGlobalPool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                307,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrWorkListTestMergeGlobalPoolTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WorkListTestMergeGlobalPoolTest>,
                    UniquePtrWorkListTestMergeGlobalPoolTest,
                >(
                    TestFactoryImpl::<WorkListTestMergeGlobalPoolTest>::new_work_list_test_merge_global_pool_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTestMergeGlobalPoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTestMergeGlobalPoolTestVtable {
    pub destroy: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub delete: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub set_up: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub tear_down: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub test_body: unsafe fn(*mut WorkListTestMergeGlobalPoolTest),
    pub setup: unsafe fn(*mut WorkListTestMergeGlobalPoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WORK_LIST_TEST_MERGE_GLOBAL_POOL_TEST_VTABLE: rt::Const<(
    rt::VTable<WorkListTestMergeGlobalPoolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTestMergeGlobalPoolTestVtable {
        destroy: WorkListTestMergeGlobalPoolTest::destroy,
        delete: |p0| unsafe {
            WorkListTestMergeGlobalPoolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WorkListTestMergeGlobalPoolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
