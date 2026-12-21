// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-utils-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrTorqueUtilsFileUriDecodeIllegalTest, UniquePtrTorqueUtilsFileUriDecodeTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT_STATIC, OptionalStringBasicString, nullopt_t};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::torque::utils::file_uri_decode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtilsFileUriDecodeIllegalTest {
    pub base: Test,
}

rt::derives!(TorqueUtilsFileUriDecodeIllegalTest, base: Test);

impl TorqueUtilsFileUriDecodeIllegalTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                file_uri_decode(t.p(), string_view::of(c"http://wrong.scheme"));
                EqHelper::compare::<OptionalStringBasicString, nullopt_t, ()>(
                    gtest_ar.p(),
                    c"FileUriDecode(\"http://wrong.scheme\")".p(),
                    c"std::nullopt".p(),
                    t.live(),
                    NULLOPT_STATIC.p(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                        15,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                file_uri_decode(t.p(), string_view::of(c"file://wrong-escape%"));
                EqHelper::compare::<OptionalStringBasicString, nullopt_t, ()>(
                    gtest_ar.p(),
                    c"FileUriDecode(\"file://wrong-escape%\")".p(),
                    c"std::nullopt".p(),
                    t.live(),
                    NULLOPT_STATIC.p(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                        16,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, OptionalStringBasicString);
                file_uri_decode(t.p(), string_view::of(c"file://another-wrong-escape%a"));
                EqHelper::compare::<OptionalStringBasicString, nullopt_t, ()>(
                    gtest_ar.p(),
                    c"FileUriDecode(\"file://another-wrong-escape%a\")".p(),
                    c"std::nullopt".p(),
                    t.live(),
                    NULLOPT_STATIC.p(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                        17,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, OptionalStringBasicString);
            file_uri_decode(t.p(), string_view::of(c"file://no-hex-escape%0g"));
            EqHelper::compare::<OptionalStringBasicString, nullopt_t, ()>(
                gtest_ar.p(),
                c"FileUriDecode(\"file://no-hex-escape%0g\")".p(),
                c"std::nullopt".p(),
                t.live(),
                NULLOPT_STATIC.p(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                    18,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TorqueUtils".p(), rt::zeroed!(allocator<i8>))).0), c"FileUriDecodeIllegal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/torque-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/torque-utils-unittest.cc".p(), 14), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/torque-utils-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTorqueUtilsFileUriDecodeIllegalTest>(TestFactoryImpl::<TorqueUtilsFileUriDecodeIllegalTest>::new_torque_utils_file_uri_decode_illegal_test())).0).release().cast())
    };
}

impl TorqueUtilsFileUriDecodeIllegalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UTILS_FILE_URI_DECODE_ILLEGAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TorqueUtilsFileUriDecodeIllegalTestVtable {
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
pub struct TorqueUtilsFileUriDecodeTest {
    pub base: Test,
}

rt::derives!(TorqueUtilsFileUriDecodeTest, base: Test);

impl TorqueUtilsFileUriDecodeTest {
    pub unsafe fn test_body(&self) {
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, OptionalStringBasicString);
            file_uri_decode(t.p(), string_view::of(c"file:///some/src/file.tq"));
            EqHelper::compare::<_, [i8; 18], ()>(
                gtest_ar.p(),
                c"FileUriDecode(\"file:///some/src/file.tq\").value()".p(),
                c"\"/some/src/file.tq\"".p(),
                t.live().value_move(),
                Ptr::new(rt::literal(b"/some/src/file.tq\0")),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                    29,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TORQUE_UTILS_FILE_URI_DECODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_torque_utils_file_uri_decode_test_test_info() {
    *TORQUE_UTILS_FILE_URI_DECODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TorqueUtils".p(), rt::zeroed!(allocator<i8>))).0),
            c"FileUriDecode".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/torque-utils-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTorqueUtilsFileUriDecodeTest>(
                    TestFactoryImpl::<TorqueUtilsFileUriDecodeTest>::new_torque_utils_file_uri_decode_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TorqueUtilsFileUriDecodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TORQUE_UTILS_FILE_URI_DECODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TorqueUtilsFileUriDecodeTestVtable {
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
