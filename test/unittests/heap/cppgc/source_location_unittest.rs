// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/source-location-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrSourceLocationTestCurrentTest, UniquePtrSourceLocationTestDefaultCtorTest,
    UniquePtrSourceLocationTestToStringTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{add_str, string};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_338_VALUE, SOURCE_LOCATION_IMPL_478_VALUE,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

pub static FILE_NAME: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"source-location-unittest.cc"));

pub unsafe fn contains(base_string: Ptr<string>, substring: Ptr<string>) -> bool {
    base_string.find(substring, 0) != usize::MAX
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestDefaultCtorTest {
    pub base: Test,
}

rt::derives!(SourceLocationTestDefaultCtorTest, base: Test);

impl SourceLocationTestDefaultCtorTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 1], Ptr<i8>, ()>(c"\"\"".p(), c"loc.Function()".p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), Ptr::to(&mut TEST_BODY_LOC.p().function())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                        23,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 1], Ptr<i8>, ()>(c"\"\"".p(), c"loc.FileName()".p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), Ptr::to(&mut TEST_BODY_LOC.p().file_name())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                        24,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut 0),
            u32,
            usize,
            c"0u",
            c"loc.Line()",
            c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
            25
        );
        expect_eq_2!(
            Ptr::to(&mut false),
            TEST_BODY_LOC.p(),
            bool,
            SourceLocation,
            c"false",
            c"loc",
            c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
            26
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SourceLocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DefaultCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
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
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSourceLocationTestDefaultCtorTest>(
                    TestFactoryImpl::<SourceLocationTestDefaultCtorTest>::new_source_location_test_default_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_LOC: rt::Const<SourceLocation> = rt::Const::new(rt::zeroed());

impl SourceLocationTestDefaultCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SOURCE_LOCATION_TEST_DEFAULT_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SourceLocationTestDefaultCtorTestVtable {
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

pub unsafe fn test_source_location_current() {
    expect_eq!(
        Ptr::to(&mut true),
        TEST_SOURCE_LOCATION_CURRENT_LOC.p(),
        bool,
        SourceLocation,
        c"true",
        c"loc",
        c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
        33
    );
    expect_eq!(
        NEXT_LINE_STATIC.p(),
        Ptr::to(&mut 32),
        usize,
        usize,
        c"kNextLine",
        c"loc.Line()",
        c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
        34
    );
    expect_true!(
        contains(
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    TEST_SOURCE_LOCATION_CURRENT_LOC.p().file_name(),
                    rt::zeroed!(allocator<i8>)
                ))
                .0
            ),
            Ptr::to(&mut rt::scoped(string::with_value(FILE_NAME.p().cast(), rt::zeroed!(allocator<i8>))).0)
        ),
        c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
        c"Contains(loc.FileName(), kFileName)",
        35
    );
    expect_true_2!(
        contains(
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    TEST_SOURCE_LOCATION_CURRENT_LOC.p().function(),
                    rt::zeroed!(allocator<i8>)
                ))
                .0
            ),
            Ptr::to(&mut rt::scoped(string::with_value(FUNCTION_NAME.p().cast(), rt::zeroed!(allocator<i8>))).0)
        ),
        c"../../test/unittests/heap/cppgc/source-location-unittest.cc",
        c"Contains(loc.Function(), kFunctionName)",
        36
    );
}

pub static FUNCTION_NAME: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"TestSourceLocationCurrent"));

pub const NEXT_LINE: usize = 31 + 1;

pub static NEXT_LINE_STATIC: rt::Const<usize> = rt::Const::new(NEXT_LINE);

pub static TEST_SOURCE_LOCATION_CURRENT_LOC: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc: source_location { __ptr: SOURCE_LOCATION_IMPL_478_VALUE.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestCurrentTest {
    pub base: Test,
}

rt::derives!(SourceLocationTestCurrentTest, base: Test);

impl SourceLocationTestCurrentTest {
    pub unsafe fn test_body(&self) { test_source_location_current(); }
}

pub static SOURCE_LOCATION_TEST_CURRENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_source_location_test_current_test_test_info() {
    *SOURCE_LOCATION_TEST_CURRENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SourceLocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Current".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSourceLocationTestCurrentTest>(
                    TestFactoryImpl::<SourceLocationTestCurrentTest>::new_source_location_test_current_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SourceLocationTestCurrentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SOURCE_LOCATION_TEST_CURRENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: SourceLocationTestCurrentTestVtable {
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

pub unsafe fn test_to_string() {
    if TEST_TO_STRING_DESCRIPTOR_GUARD.begin() {
        {
            rt::temp!(t, string);
            add_str(
                TEST_TO_STRING_DESCRIPTOR.start(),
                c"void cppgc::internal::TestToString()@../../test/unittests/heap/cppgc/source-location-unittest.cc:"
                    .p(),
                {
                    to_string(t.p().raw(), 44 + 1);
                    t.live()
                },
            );
        }
        rt::at_exit!(TEST_TO_STRING_DESCRIPTOR.start());
        TEST_TO_STRING_DESCRIPTOR_GUARD.end();
    }
    rt::object!(string, string = TEST_TO_STRING_LOC.p().to_string());
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"kDescriptor".p(), c"string".p(), TEST_TO_STRING_DESCRIPTOR.p(), string));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                47,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub static TEST_TO_STRING_DESCRIPTOR: rt::Late<string> = rt::Late::zeroed();

pub static TEST_TO_STRING_DESCRIPTOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static TEST_TO_STRING_LOC: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc: source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTestToStringTest {
    pub base: Test,
}

rt::derives!(SourceLocationTestToStringTest, base: Test);

impl SourceLocationTestToStringTest {
    pub unsafe fn test_body(&self) { test_to_string(); }
}

pub static SOURCE_LOCATION_TEST_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_source_location_test_to_string_test_test_info() {
    *SOURCE_LOCATION_TEST_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SourceLocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ToString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    50,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                50,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".p(),
                50,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSourceLocationTestToStringTest>(
                    TestFactoryImpl::<SourceLocationTestToStringTest>::new_source_location_test_to_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SourceLocationTestToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SOURCE_LOCATION_TEST_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: SourceLocationTestToStringTestVtable {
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
