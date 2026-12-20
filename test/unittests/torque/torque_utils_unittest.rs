// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-utils-unittest.cc

use crate::lib::memory::{
    UniquePtrTorqueUtilsFileUriDecodeIllegalTest, UniquePtrTorqueUtilsFileUriDecodeTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, OptionalStringBasicString, nullopt_t};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::torque::utils::file_uri_decode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct TorqueUtilsFileUriDecodeIllegalTest {
    pub base: Test,
}

impl TorqueUtilsFileUriDecodeIllegalTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                EqHelper::compare::<OptionalStringBasicString, nullopt_t>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"http://wrong.scheme\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        file_uri_decode(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"http://wrong.scheme".as_ptr(),
                                __size: 19,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    },
                    NULLOPT_STATIC.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        15,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                EqHelper::compare::<OptionalStringBasicString, nullopt_t>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://wrong-escape%\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        file_uri_decode(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"file://wrong-escape%".as_ptr(),
                                __size: 20,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    },
                    NULLOPT_STATIC.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                EqHelper::compare::<OptionalStringBasicString, nullopt_t>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://another-wrong-escape%a\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        file_uri_decode(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"file://another-wrong-escape%a".as_ptr(),
                                __size: 29,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    },
                    NULLOPT_STATIC.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                EqHelper::compare::<OptionalStringBasicString, nullopt_t>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://no-hex-escape%0g\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        file_uri_decode(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"file://no-hex-escape%0g".as_ptr(),
                                __size: 23,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    },
                    NULLOPT_STATIC.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        18,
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
        rt::temp!(t_4, UniquePtrTorqueUtilsFileUriDecodeIllegalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TorqueUtils".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FileUriDecodeIllegal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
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
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrTorqueUtilsFileUriDecodeIllegalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TorqueUtilsFileUriDecodeIllegalTest>>(TestFactoryImplVtable::<TorqueUtilsFileUriDecodeIllegalTest>::new_torque_utils_file_uri_decode_illegal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUtilsFileUriDecodeIllegalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TORQUE_UTILS_FILE_URI_DECODE_ILLEGAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtilsFileUriDecodeIllegalTestVtable {
    pub destroy: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest),
    pub delete: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest),
    pub set_up: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest),
    pub tear_down: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest),
    pub test_body: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest),
    pub setup: unsafe fn(*mut TorqueUtilsFileUriDecodeIllegalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UTILS_FILE_URI_DECODE_ILLEGAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TorqueUtilsFileUriDecodeIllegalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUtilsFileUriDecodeIllegalTestVtable {
        destroy: TorqueUtilsFileUriDecodeIllegalTest::destroy,
        delete: |p0| unsafe {
            TorqueUtilsFileUriDecodeIllegalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TorqueUtilsFileUriDecodeIllegalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtilsFileUriDecodeTest {
    pub base: Test,
}

impl TorqueUtilsFileUriDecodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                EqHelper::compare::<basic_string<i8>, [i8; 18]>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file:///some/src/file.tq\").value()".as_ptr(),
                    c"\"/some/src/file.tq\"".as_ptr(),
                    OptionalStringBasicString::value_mut_5({
                        file_uri_decode(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"file:///some/src/file.tq".as_ptr(),
                                __size: 24,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    }),
                    rt::literal(b"/some/src/file.tq\0"),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TORQUE_UTILS_FILE_URI_DECODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_torque_utils_file_uri_decode_test_test_info() {
    *TORQUE_UTILS_FILE_URI_DECODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTorqueUtilsFileUriDecodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TorqueUtils".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FileUriDecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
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
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                21,
            ),
            UniquePtrTorqueUtilsFileUriDecodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TorqueUtilsFileUriDecodeTest>>(
                    TestFactoryImplVtable::<TorqueUtilsFileUriDecodeTest>::new_torque_utils_file_uri_decode_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUtilsFileUriDecodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TORQUE_UTILS_FILE_URI_DECODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtilsFileUriDecodeTestVtable {
    pub destroy: unsafe fn(*mut TorqueUtilsFileUriDecodeTest),
    pub delete: unsafe fn(*mut TorqueUtilsFileUriDecodeTest),
    pub set_up: unsafe fn(*mut TorqueUtilsFileUriDecodeTest),
    pub tear_down: unsafe fn(*mut TorqueUtilsFileUriDecodeTest),
    pub test_body: unsafe fn(*mut TorqueUtilsFileUriDecodeTest),
    pub setup: unsafe fn(*mut TorqueUtilsFileUriDecodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TORQUE_UTILS_FILE_URI_DECODE_TEST_VTABLE: rt::Const<(rt::VTable<TorqueUtilsFileUriDecodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueUtilsFileUriDecodeTestVtable {
            destroy: TorqueUtilsFileUriDecodeTest::destroy,
            delete: |p0| unsafe {
                TorqueUtilsFileUriDecodeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TorqueUtilsFileUriDecodeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
