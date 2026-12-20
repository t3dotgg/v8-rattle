// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-progress-tracker-unittest.cc

use crate::lib::memory::{
    UniquePtrMarkingProgressTrackerDefaultDisabledTest, UniquePtrMarkingProgressTrackerEnabledAfterExplicitEnableTest,
    UniquePtrMarkingProgressTrackerGetNextChunkToMarkIncrementsTest, UniquePtrMarkingProgressTrackerNumberOfChunksTest,
    UniquePtrMarkingProgressTrackerResetIfEnabledOnDisabledTest,
    UniquePtrMarkingProgressTrackerResetIfEnabledOnEnabledTest, UniquePtrMarkingProgressTrackerZerothChunkFirstTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

pub const OBJECT_SIZE: usize = 1 << 18;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerDefaultDisabledTest {
    pub base: Test,
}

impl MarkingProgressTrackerDefaultDisabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let progress_tracker = MarkingProgressTracker::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        16,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerDefaultDisabledTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultDisabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrMarkingProgressTrackerDefaultDisabledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerDefaultDisabledTest>>(TestFactoryImplVtable::<MarkingProgressTrackerDefaultDisabledTest>::new_marking_progress_tracker_default_disabled_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerDefaultDisabledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_DEFAULT_DISABLED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerDefaultDisabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerDefaultDisabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_DEFAULT_DISABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerDefaultDisabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerDefaultDisabledTestVtable {
        destroy: MarkingProgressTrackerDefaultDisabledTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerDefaultDisabledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerDefaultDisabledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    pub base: Test,
}

impl MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::enable(&raw mut progress_tracker, OBJECT_SIZE);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        22,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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

pub static MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_enabled_after_explicit_enable_test_test_info() {
    *MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerEnabledAfterExplicitEnableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnabledAfterExplicitEnable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrMarkingProgressTrackerEnabledAfterExplicitEnableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerEnabledAfterExplicitEnableTest>>(TestFactoryImplVtable::<MarkingProgressTrackerEnabledAfterExplicitEnableTest>::new_marking_progress_tracker_enabled_after_explicit_enable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerEnabledAfterExplicitEnableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest),
    pub setup:
        unsafe fn(*mut MarkingProgressTrackerEnabledAfterExplicitEnableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_ENABLED_AFTER_EXPLICIT_ENABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerEnabledAfterExplicitEnableTestVtable {
        destroy: MarkingProgressTrackerEnabledAfterExplicitEnableTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerEnabledAfterExplicitEnableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerEnabledAfterExplicitEnableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerZerothChunkFirstTest {
    pub base: Test,
}

impl MarkingProgressTrackerZerothChunkFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::enable(&raw mut progress_tracker, OBJECT_SIZE);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                &0,
                &MarkingProgressTracker::get_next_chunk_to_mark(&raw mut progress_tracker),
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
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_zeroth_chunk_first_test_test_info() {
    *MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerZerothChunkFirstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZerothChunkFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrMarkingProgressTrackerZerothChunkFirstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerZerothChunkFirstTest>>(TestFactoryImplVtable::<MarkingProgressTrackerZerothChunkFirstTest>::new_marking_progress_tracker_zeroth_chunk_first_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerZerothChunkFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerZerothChunkFirstTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerZerothChunkFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_ZEROTH_CHUNK_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerZerothChunkFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerZerothChunkFirstTestVtable {
        destroy: MarkingProgressTrackerZerothChunkFirstTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerZerothChunkFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerZerothChunkFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerNumberOfChunksTest {
    pub base: Test,
}

impl MarkingProgressTrackerNumberOfChunksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::enable(&raw mut progress_tracker, OBJECT_SIZE);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"(kObjectSize + MarkingProgressTracker::kChunkSize - 1) / MarkingProgressTracker::kChunkSize".as_ptr(),
                c"progress_tracker.TotalNumberOfChunks()".as_ptr(),
                &((OBJECT_SIZE + MarkingProgressTracker::CHUNK_SIZE - 1) / MarkingProgressTracker::CHUNK_SIZE),
                &MarkingProgressTracker::total_number_of_chunks(&raw const progress_tracker),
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
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_number_of_chunks_test_test_info() {
    *MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerNumberOfChunksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberOfChunks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrMarkingProgressTrackerNumberOfChunksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerNumberOfChunksTest>>(TestFactoryImplVtable::<MarkingProgressTrackerNumberOfChunksTest>::new_marking_progress_tracker_number_of_chunks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerNumberOfChunksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerNumberOfChunksTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerNumberOfChunksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_NUMBER_OF_CHUNKS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerNumberOfChunksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerNumberOfChunksTestVtable {
        destroy: MarkingProgressTrackerNumberOfChunksTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerNumberOfChunksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerNumberOfChunksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    pub base: Test,
}

impl MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::enable(&raw mut progress_tracker, OBJECT_SIZE);
        let num_chunks = MarkingProgressTracker::total_number_of_chunks(&raw const progress_tracker);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
        let mut i: usize = 0;
        while i < num_chunks {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                    c"i".as_ptr(),
                    &MarkingProgressTracker::get_next_chunk_to_mark(&raw mut progress_tracker),
                    &raw const i,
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
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_get_next_chunk_to_mark_increments_test_test_info() {
    *MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerGetNextChunkToMarkIncrementsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetNextChunkToMarkIncrements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrMarkingProgressTrackerGetNextChunkToMarkIncrementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerGetNextChunkToMarkIncrementsTest>>(TestFactoryImplVtable::<MarkingProgressTrackerGetNextChunkToMarkIncrementsTest>::new_marking_progress_tracker_get_next_chunk_to_mark_increments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerGetNextChunkToMarkIncrementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest),
    pub setup:
        unsafe fn(*mut MarkingProgressTrackerGetNextChunkToMarkIncrementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_GET_NEXT_CHUNK_TO_MARK_INCREMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerGetNextChunkToMarkIncrementsTestVtable {
        destroy: MarkingProgressTrackerGetNextChunkToMarkIncrementsTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerGetNextChunkToMarkIncrementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerGetNextChunkToMarkIncrementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    pub base: Test,
}

impl MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::reset_if_enabled(&raw mut progress_tracker);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_reset_if_enabled_on_disabled_test_test_info() {
    *MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerResetIfEnabledOnDisabledTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResetIfEnabledOnDisabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrMarkingProgressTrackerResetIfEnabledOnDisabledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerResetIfEnabledOnDisabledTest>>(TestFactoryImplVtable::<MarkingProgressTrackerResetIfEnabledOnDisabledTest>::new_marking_progress_tracker_reset_if_enabled_on_disabled_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerResetIfEnabledOnDisabledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnDisabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_DISABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerResetIfEnabledOnDisabledTestVtable {
        destroy: MarkingProgressTrackerResetIfEnabledOnDisabledTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerResetIfEnabledOnDisabledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerResetIfEnabledOnDisabledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    pub base: Test,
}

impl MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::enable(&raw mut progress_tracker, OBJECT_SIZE);
        MarkingProgressTracker::get_next_chunk_to_mark(&raw mut progress_tracker);
        MarkingProgressTracker::reset_if_enabled(&raw mut progress_tracker);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingProgressTracker::is_enabled(
                        &raw const progress_tracker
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                &0,
                &MarkingProgressTracker::get_next_chunk_to_mark(&raw mut progress_tracker),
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
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marking_progress_tracker_reset_if_enabled_on_enabled_test_test_info() {
    *MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkingProgressTrackerResetIfEnabledOnEnabledTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResetIfEnabledOnEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrMarkingProgressTrackerResetIfEnabledOnEnabledTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkingProgressTrackerResetIfEnabledOnEnabledTest>>(TestFactoryImplVtable::<MarkingProgressTrackerResetIfEnabledOnEnabledTest>::new_marking_progress_tracker_reset_if_enabled_on_enabled_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTrackerResetIfEnabledOnEnabledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable {
    pub destroy: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub delete: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub set_up: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub tear_down: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub test_body: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest),
    pub setup: unsafe fn(*mut MarkingProgressTrackerResetIfEnabledOnEnabledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_PROGRESS_TRACKER_RESET_IF_ENABLED_ON_ENABLED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTrackerResetIfEnabledOnEnabledTestVtable {
        destroy: MarkingProgressTrackerResetIfEnabledOnEnabledTest::destroy,
        delete: |p0| unsafe {
            MarkingProgressTrackerResetIfEnabledOnEnabledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkingProgressTrackerResetIfEnabledOnEnabledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
