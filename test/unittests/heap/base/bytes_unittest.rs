// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/bytes-unittest.cc

use crate::lib::memory::{
    UniquePtrBytesAndDurationTestClearTest, UniquePtrBytesAndDurationTestEmptyTest,
    UniquePtrBytesAndDurationTestInitialAsAverageTest, UniquePtrBytesAndDurationTestMakeBytesAndDurationTest,
    UniquePtrBytesAndDurationTestMaxSpeedTest, UniquePtrBytesAndDurationTestMinSpeedTest,
    UniquePtrBytesAndDurationTestRingBufferAverageTest, UniquePtrBytesAndDurationTestSelectedDurationTest,
    UniquePtrSmoothedBytesAndDurationUpdateTest, UniquePtrSmoothedBytesAndDurationZeroDeltaTest, allocator,
    make_unique,
};
use crate::lib::optional::{NULLOPT, NULLOPT_STATIC, nullopt_t, optional};
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::ring_buffer::{RING_BUFFER_SIZE, RingBuffer};
use crate::src::heap::base::bytes::{BytesAndDuration, SmoothedBytesAndDuration, average_speed};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMakeBytesAndDurationTest {
    pub base: Test,
}

impl BytesAndDurationTestMakeBytesAndDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bad = BytesAndDuration::with_bytes(17, TimeDelta::from_milliseconds(35));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"bad.bytes".as_ptr(),
                c"17u".as_ptr(),
                &raw const bad.bytes,
                &17,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<isize, i32>(
                &raw mut gtest_ar,
                c"bad.duration.InMilliseconds()".as_ptr(),
                c"35".as_ptr(),
                &TimeDelta::in_milliseconds(&raw const bad.duration),
                &35,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        17,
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
        rt::temp!(t_4, UniquePtrBytesAndDurationTestMakeBytesAndDurationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MakeBytesAndDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                13,
            ),
            UniquePtrBytesAndDurationTestMakeBytesAndDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestMakeBytesAndDurationTest>>(TestFactoryImplVtable::<BytesAndDurationTestMakeBytesAndDurationTest>::new_bytes_and_duration_test_make_bytes_and_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestMakeBytesAndDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMakeBytesAndDurationTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMakeBytesAndDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestMakeBytesAndDurationTestVtable {
        destroy: BytesAndDurationTestMakeBytesAndDurationTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestMakeBytesAndDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestMakeBytesAndDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestInitialAsAverageTest {
    pub base: Test,
}

impl BytesAndDurationTestInitialAsAverageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(&raw mut gtest_ar, c"100.0 / 2".as_ptr(), c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), std::nullopt)".as_ptr(), 100.0 / 2.0, *optional::<f64>::deref_mut_3(&mut average_speed(buffer, BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2)), optional::<TimeDelta>::from_nullopt_t(NULLOPT), 0, usize::MAX)));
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_initial_as_average_test_test_info() {
    *BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestInitialAsAverageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitialAsAverage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrBytesAndDurationTestInitialAsAverageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestInitialAsAverageTest>>(TestFactoryImplVtable::<BytesAndDurationTestInitialAsAverageTest>::new_bytes_and_duration_test_initial_as_average_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestInitialAsAverageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestInitialAsAverageTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestInitialAsAverageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestInitialAsAverageTestVtable {
        destroy: BytesAndDurationTestInitialAsAverageTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestInitialAsAverageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestInitialAsAverageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestSelectedDurationTest {
    pub base: Test,
}

impl BytesAndDurationTestSelectedDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        // The entry will be ignored because of the selected duration below filtering
        // for the last 2ms.
        RingBuffer::<BytesAndDuration>::push(
            buffer,
            &BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(8)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(&raw mut gtest_ar, c"100.0 / 2".as_ptr(), c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), v8::base::TimeDelta::FromMilliseconds(2))".as_ptr(), 100.0 / 2.0, *optional::<f64>::deref_mut_3(&mut average_speed(buffer, BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2)), optional::<TimeDelta>::from_v(TimeDelta::from_milliseconds(2)), 0, usize::MAX)));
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_selected_duration_test_test_info() {
    *BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestSelectedDurationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SelectedDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrBytesAndDurationTestSelectedDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestSelectedDurationTest>>(TestFactoryImplVtable::<BytesAndDurationTestSelectedDurationTest>::new_bytes_and_duration_test_selected_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestSelectedDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestSelectedDurationTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestSelectedDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestSelectedDurationTestVtable {
        destroy: BytesAndDurationTestSelectedDurationTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestSelectedDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestSelectedDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestEmptyTest {
    pub base: Test,
}

impl BytesAndDurationTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<nullopt_t, optional<f64>>(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                NULLOPT_STATIC.p(),
                &average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_empty_test_test_info() {
    *BYTES_AND_DURATION_TEST_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrBytesAndDurationTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestEmptyTest>>(
                    TestFactoryImplVtable::<BytesAndDurationTestEmptyTest>::new_bytes_and_duration_test_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytesAndDurationTestEmptyTestVtable {
            destroy: BytesAndDurationTestEmptyTest::destroy,
            delete: |p0| unsafe {
                BytesAndDurationTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytesAndDurationTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestClearTest {
    pub base: Test,
}

impl BytesAndDurationTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        RingBuffer::<BytesAndDuration>::push(
            buffer,
            &BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"100.0 / 2".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                100.0 / 2.0,
                *optional::<f64>::deref_mut_3(&mut average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        RingBuffer::<BytesAndDuration>::clear(buffer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<nullopt_t, optional<f64>>(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                NULLOPT_STATIC.p(),
                &average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_clear_test_test_info() {
    *BYTES_AND_DURATION_TEST_CLEAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestClearTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrBytesAndDurationTestClearTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestClearTest>>(
                    TestFactoryImplVtable::<BytesAndDurationTestClearTest>::new_bytes_and_duration_test_clear_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestClearTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytesAndDurationTestClearTestVtable {
            destroy: BytesAndDurationTestClearTest::destroy,
            delete: |p0| unsafe {
                BytesAndDurationTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BytesAndDurationTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMaxSpeedTest {
    pub base: Test,
}

impl BytesAndDurationTestMaxSpeedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        RingBuffer::<BytesAndDuration>::push(
            buffer,
            &BytesAndDuration::with_bytes(MAX_BYTES_PER_MS, TimeDelta::from_milliseconds_d(0.5)),
        );
        let bounded_speed = *optional::<f64>::deref_mut_3(&mut average_speed(
            buffer,
            BytesAndDuration::new(),
            optional::<TimeDelta>::from_nullopt_t(NULLOPT),
            0,
            MAX_BYTES_PER_MS,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"double{kMaxBytesPerMs}".as_ptr(),
                c"bounded_speed".as_ptr(),
                MAX_BYTES_PER_MS as f64,
                bounded_speed,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_max_speed_test_test_info() {
    *BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestMaxSpeedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxSpeed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrBytesAndDurationTestMaxSpeedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestMaxSpeedTest>>(TestFactoryImplVtable::<BytesAndDurationTestMaxSpeedTest>::new_bytes_and_duration_test_max_speed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAX_BYTES_PER_MS: usize = 1024;

impl BytesAndDurationTestMaxSpeedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMaxSpeedTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMaxSpeedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestMaxSpeedTestVtable {
        destroy: BytesAndDurationTestMaxSpeedTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestMaxSpeedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestMaxSpeedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMinSpeedTest {
    pub base: Test,
}

impl BytesAndDurationTestMinSpeedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        RingBuffer::<BytesAndDuration>::push(
            buffer,
            &BytesAndDuration::with_bytes(MIN_BYTES_PER_MS, TimeDelta::from_milliseconds_d(2.0)),
        );
        let bounded_speed = *optional::<f64>::deref_mut_3(&mut average_speed(
            buffer,
            BytesAndDuration::new(),
            optional::<TimeDelta>::from_nullopt_t(NULLOPT),
            MIN_BYTES_PER_MS,
            usize::MAX,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"double{kMinBytesPerMs}".as_ptr(),
                c"bounded_speed".as_ptr(),
                MIN_BYTES_PER_MS as f64,
                bounded_speed,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_min_speed_test_test_info() {
    *BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestMinSpeedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MinSpeed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrBytesAndDurationTestMinSpeedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestMinSpeedTest>>(TestFactoryImplVtable::<BytesAndDurationTestMinSpeedTest>::new_bytes_and_duration_test_min_speed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MIN_BYTES_PER_MS: usize = 1;

impl BytesAndDurationTestMinSpeedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMinSpeedTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMinSpeedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMinSpeedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestMinSpeedTestVtable {
        destroy: BytesAndDurationTestMinSpeedTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestMinSpeedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestMinSpeedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestRingBufferAverageTest {
    pub base: Test,
}

impl BytesAndDurationTestRingBufferAverageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer = RingBuffer::<BytesAndDuration>::construct());
        let mut sum: usize = 0;
        for i in 0..RING_BUFFER_SIZE as usize {
            sum = sum.wrapping_add(i + 1);
            RingBuffer::<BytesAndDuration>::push(
                buffer,
                &BytesAndDuration::with_bytes(i + 1, TimeDelta::from_milliseconds_d(1.0)),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_floating_point_eq(
                    &raw mut gtest_ar,
                    c"static_cast<double>(sum) / (i + 1)".as_ptr(),
                    c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                    sum as f64 / (i + 1) as f64,
                    *optional::<f64>::deref_mut_3(&mut average_speed(
                        buffer,
                        BytesAndDuration::new(),
                        optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                        0,
                        usize::MAX,
                    )),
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
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"static_cast<double>(sum) / BytesAndDurationBuffer::kSize".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                sum as f64 / RING_BUFFER_SIZE as i32 as f64,
                *optional::<f64>::deref_mut_3(&mut average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Overflow the ring buffer.
        RingBuffer::<BytesAndDuration>::push(
            buffer,
            &BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"static_cast<double>(sum + 100 - 1) / BytesAndDurationBuffer::kSize".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                sum.wrapping_add(100).wrapping_sub(1) as f64 / RING_BUFFER_SIZE as i32 as f64,
                *optional::<f64>::deref_mut_3(&mut average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional::<TimeDelta>::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_ring_buffer_average_test_test_info() {
    *BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytesAndDurationTestRingBufferAverageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RingBufferAverage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrBytesAndDurationTestRingBufferAverageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytesAndDurationTestRingBufferAverageTest>>(TestFactoryImplVtable::<BytesAndDurationTestRingBufferAverageTest>::new_bytes_and_duration_test_ring_buffer_average_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTestRingBufferAverageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestRingBufferAverageTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestRingBufferAverageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTestRingBufferAverageTestVtable {
        destroy: BytesAndDurationTestRingBufferAverageTest::destroy,
        delete: |p0| unsafe {
            BytesAndDurationTestRingBufferAverageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytesAndDurationTestRingBufferAverageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationZeroDeltaTest {
    pub base: Test,
}

impl SmoothedBytesAndDurationZeroDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut smoothed_throughput =
            SmoothedBytesAndDuration::new(TimeDelta::from_seconds(1), TimeDelta::from_seconds(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // NaN rate is ignored.
        SmoothedBytesAndDuration::update(
            &raw mut smoothed_throughput,
            BytesAndDuration::with_bytes(10, TimeDelta::new()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_smoothed_bytes_and_duration_zero_delta_test_test_info() {
    *SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmoothedBytesAndDurationZeroDeltaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmoothedBytesAndDuration".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrSmoothedBytesAndDurationZeroDeltaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmoothedBytesAndDurationZeroDeltaTest>>(TestFactoryImplVtable::<SmoothedBytesAndDurationZeroDeltaTest>::new_smoothed_bytes_and_duration_zero_delta_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmoothedBytesAndDurationZeroDeltaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationZeroDeltaTestVtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub delete: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub set_up: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub tear_down: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub test_body: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub setup: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDurationZeroDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmoothedBytesAndDurationZeroDeltaTestVtable {
        destroy: SmoothedBytesAndDurationZeroDeltaTest::destroy,
        delete: |p0| unsafe {
            SmoothedBytesAndDurationZeroDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmoothedBytesAndDurationZeroDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationUpdateTest {
    pub base: Test,
}

impl SmoothedBytesAndDurationUpdateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut smoothed_throughput =
            SmoothedBytesAndDuration::new(TimeDelta::from_milliseconds(1), TimeDelta::from_milliseconds(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Smoothed update from the original throughput, with 1ms half-life.
        SmoothedBytesAndDuration::update(
            &raw mut smoothed_throughput,
            BytesAndDuration::with_bytes(10, TimeDelta::from_milliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"5.0".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
                &5.0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // After long enough, the throughput will converge.
        SmoothedBytesAndDuration::update(
            &raw mut smoothed_throughput,
            BytesAndDuration::with_bytes(1000, TimeDelta::from_milliseconds(1000)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"1.0".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
                &1.0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The throughput decays with a half-life of 1ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughputForTesting( v8::base::TimeDelta::FromMilliseconds(1))".as_ptr(),
                c"0.5".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput_for_testing(
                    &raw const smoothed_throughput,
                    TimeDelta::from_milliseconds(1),
                ),
                &0.5,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmoothedBytesAndDuration::update(
            &raw mut smoothed_throughput,
            BytesAndDuration::with_bytes(0, TimeDelta::from_milliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0.5".as_ptr(),
                &SmoothedBytesAndDuration::get_throughput(&raw const smoothed_throughput),
                &0.5,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_smoothed_bytes_and_duration_update_test_test_info() {
    *SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmoothedBytesAndDurationUpdateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmoothedBytesAndDuration".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Update".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrSmoothedBytesAndDurationUpdateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmoothedBytesAndDurationUpdateTest>>(TestFactoryImplVtable::<SmoothedBytesAndDurationUpdateTest>::new_smoothed_bytes_and_duration_update_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmoothedBytesAndDurationUpdateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationUpdateTestVtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub delete: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub set_up: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub tear_down: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub test_body: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub setup: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDurationUpdateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmoothedBytesAndDurationUpdateTestVtable {
        destroy: SmoothedBytesAndDurationUpdateTest::destroy,
        delete: |p0| unsafe {
            SmoothedBytesAndDurationUpdateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmoothedBytesAndDurationUpdateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
