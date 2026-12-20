// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/source-location-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrSourceLocationTestCurrentTest, UniquePtrSourceLocationTestDefaultCtorTest,
    UniquePtrSourceLocationTestToStringTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_273_VALUE, SOURCE_LOCATION_IMPL_350_VALUE,
};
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
use crate::third_party::libc__::src::src::string::to_string;

pub static FILE_NAME: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"source-location-unittest.cc"));

pub unsafe fn contains(base_string: *const basic_string<i8>, substring: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::find(base_string, substring, 0) != usize::MAX
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestDefaultCtorTest {
    pub base: Test,
}

impl SourceLocationTestDefaultCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 1], *const i8>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"loc.Function()".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &(*TEST_BODY_LOC.p()).function(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 1], *const i8>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"loc.FileName()".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &(*TEST_BODY_LOC.p()).file_name(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), c"loc.Line()".as_ptr(), &0, &0);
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, SourceLocation>(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"loc".as_ptr(),
                &false,
                TEST_BODY_LOC.p(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        26,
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
        rt::temp!(t_4, UniquePtrSourceLocationTestDefaultCtorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrSourceLocationTestDefaultCtorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourceLocationTestDefaultCtorTest>>(TestFactoryImplVtable::<SourceLocationTestDefaultCtorTest>::new_source_location_test_default_ctor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_LOC: rt::Const<SourceLocation> = rt::Const::new(rt::zeroed());

impl SourceLocationTestDefaultCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SOURCE_LOCATION_TEST_DEFAULT_CTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestDefaultCtorTestVtable {
    pub destroy: unsafe fn(*mut SourceLocationTestDefaultCtorTest),
    pub delete: unsafe fn(*mut SourceLocationTestDefaultCtorTest),
    pub set_up: unsafe fn(*mut SourceLocationTestDefaultCtorTest),
    pub tear_down: unsafe fn(*mut SourceLocationTestDefaultCtorTest),
    pub test_body: unsafe fn(*mut SourceLocationTestDefaultCtorTest),
    pub setup: unsafe fn(*mut SourceLocationTestDefaultCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_LOCATION_TEST_DEFAULT_CTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SourceLocationTestDefaultCtorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourceLocationTestDefaultCtorTestVtable {
        destroy: SourceLocationTestDefaultCtorTest::destroy,
        delete: |p0| unsafe {
            SourceLocationTestDefaultCtorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SourceLocationTestDefaultCtorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_source_location_current() {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<bool, SourceLocation>(
            &raw mut gtest_ar,
            c"true".as_ptr(),
            c"loc".as_ptr(),
            &true,
            TEST_SOURCE_LOCATION_CURRENT_LOC.p(),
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
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    33,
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
            c"kNextLine".as_ptr(),
            c"loc.Line()".as_ptr(),
            NEXT_LINE_STATIC.p(),
            &32,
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
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    34,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    (*TEST_SOURCE_LOCATION_CURRENT_LOC.p()).file_name(),
                    rt::zeroed!(allocator<i8>),
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(contains(t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            FILE_NAME.p() as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    })),
                    expected_result: true,
                }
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
                        __data: c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        __size: 59,
                        _of: std::marker::PhantomData,
                    },
                    35,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Contains(loc.FileName(), kFileName)".as_ptr(),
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
            gtest_are_ = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    (*TEST_SOURCE_LOCATION_CURRENT_LOC.p()).function(),
                    rt::zeroed!(allocator<i8>),
                );
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(contains(t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            FUNCTION_NAME.p() as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    })),
                    expected_result: true,
                }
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
                        __data: c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        __size: 59,
                        _of: std::marker::PhantomData,
                    },
                    36,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Contains(loc.Function(), kFunctionName)".as_ptr(),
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

pub static FUNCTION_NAME: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"TestSourceLocationCurrent"));

pub const NEXT_LINE: usize = 31 + 1;

pub static NEXT_LINE_STATIC: rt::Const<usize> = rt::Const::new(NEXT_LINE);

pub static TEST_SOURCE_LOCATION_CURRENT_LOC: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc: source_location { __ptr: SOURCE_LOCATION_IMPL_350_VALUE.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestCurrentTest {
    pub base: Test,
}

impl SourceLocationTestCurrentTest {
    pub unsafe fn test_body(this: *mut Self) { test_source_location_current(); }
}

pub static SOURCE_LOCATION_TEST_CURRENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_source_location_test_current_test_test_info() {
    *SOURCE_LOCATION_TEST_CURRENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourceLocationTestCurrentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Current".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrSourceLocationTestCurrentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourceLocationTestCurrentTest>>(
                    TestFactoryImplVtable::<SourceLocationTestCurrentTest>::new_source_location_test_current_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourceLocationTestCurrentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SOURCE_LOCATION_TEST_CURRENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestCurrentTestVtable {
    pub destroy: unsafe fn(*mut SourceLocationTestCurrentTest),
    pub delete: unsafe fn(*mut SourceLocationTestCurrentTest),
    pub set_up: unsafe fn(*mut SourceLocationTestCurrentTest),
    pub tear_down: unsafe fn(*mut SourceLocationTestCurrentTest),
    pub test_body: unsafe fn(*mut SourceLocationTestCurrentTest),
    pub setup: unsafe fn(*mut SourceLocationTestCurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_LOCATION_TEST_CURRENT_TEST_VTABLE: rt::Const<(rt::VTable<SourceLocationTestCurrentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceLocationTestCurrentTestVtable {
            destroy: SourceLocationTestCurrentTest::destroy,
            delete: |p0| unsafe {
                SourceLocationTestCurrentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SourceLocationTestCurrentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn test_to_string() {
    if TEST_TO_STRING_DESCRIPTOR_GUARD.begin() {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(
                TEST_TO_STRING_DESCRIPTOR.start(),
                c"void cppgc::internal::TestToString()@../../test/unittests/heap/cppgc/source-location-unittest.cc:"
                    .as_ptr(),
                {
                    to_string(t.p(), 44 + 1);
                    t.live()
                },
            );
        }
        rt::at_exit!(TEST_TO_STRING_DESCRIPTOR.start());
        TEST_TO_STRING_DESCRIPTOR_GUARD.end();
    }
    rt::object!(basic_string<i8>, string = SourceLocation::to_string(TEST_TO_STRING_LOC.p()));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_string_basic_string(
            &raw mut gtest_ar,
            c"kDescriptor".as_ptr(),
            c"string".as_ptr(),
            TEST_TO_STRING_DESCRIPTOR.p(),
            string,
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
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    47,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub static TEST_TO_STRING_DESCRIPTOR: rt::Late<basic_string<i8>> = rt::Late::zeroed();

pub static TEST_TO_STRING_DESCRIPTOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static TEST_TO_STRING_LOC: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc: source_location { __ptr: SOURCE_LOCATION_IMPL_273_VALUE.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestToStringTest {
    pub base: Test,
}

impl SourceLocationTestToStringTest {
    pub unsafe fn test_body(this: *mut Self) { test_to_string(); }
}

pub static SOURCE_LOCATION_TEST_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_source_location_test_to_string_test_test_info() {
    *SOURCE_LOCATION_TEST_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSourceLocationTestToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrSourceLocationTestToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SourceLocationTestToStringTest>>(
                    TestFactoryImplVtable::<SourceLocationTestToStringTest>::new_source_location_test_to_string_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourceLocationTestToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SOURCE_LOCATION_TEST_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestToStringTestVtable {
    pub destroy: unsafe fn(*mut SourceLocationTestToStringTest),
    pub delete: unsafe fn(*mut SourceLocationTestToStringTest),
    pub set_up: unsafe fn(*mut SourceLocationTestToStringTest),
    pub tear_down: unsafe fn(*mut SourceLocationTestToStringTest),
    pub test_body: unsafe fn(*mut SourceLocationTestToStringTest),
    pub setup: unsafe fn(*mut SourceLocationTestToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SOURCE_LOCATION_TEST_TO_STRING_TEST_VTABLE: rt::Const<(rt::VTable<SourceLocationTestToStringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceLocationTestToStringTestVtable {
            destroy: SourceLocationTestToStringTest::destroy,
            delete: |p0| unsafe {
                SourceLocationTestToStringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SourceLocationTestToStringTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
