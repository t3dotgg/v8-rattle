// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/flags-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrFlagsTestBasicOperationsTest, UniquePtrFlagsTestClassScopeTest, UniquePtrFlagsTestNamespaceScopeTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags;
use crate::src::base::flags::{Flags, Flags1, Options, bitand_4};
use crate::test_::unittests::copies::src::base::flags::bitand;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_flags1;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flag1 {
    Flag1None = 0,
    Flag1First = 1 << 1,
    Flag1Second = 1 << 2,
    Flag1All = 6,
}

#[inline]
pub unsafe fn bitor(lhs: Flag1, rhs: Flag1) -> Flags1 { flags::bitor(Flags1::from_flag_flag1(lhs), rhs) }

pub unsafe fn bar(flags1: Flags1) -> Flags1 { flags1 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestBasicOperationsTest {
    pub base: Test,
}

rt::derives!(FlagsTestBasicOperationsTest, base: Test);

impl FlagsTestBasicOperationsTest {
    pub unsafe fn test_body(&self) {
        let mut a = Flags1::new();
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1None),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1None",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            32
        );
        a.bitor_assign(Flag1::Flag1First);
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1First),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1First",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            34
        );
        a = flags::bitor(a, Flag1::Flag1Second);
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1All),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1All",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            36
        );
        a.bitand_assign(Flag1::Flag1Second);
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1Second),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1Second",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            38
        );
        a = bitand(Flag1::Flag1None, a);
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1None),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1None",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            40
        );
        a.bitxor_assign(bitor(Flag1::Flag1All, Flag1::Flag1None));
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1All),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1All",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            42
        );
        let b = a.bitnot();
        expect_eq!(
            Ptr::to(&mut Flag1::Flag1All),
            Ptr::to(&mut (a.to_mask_type() as i32)),
            Flag1,
            i32,
            c"kFlag1All",
            c"static_cast<int>(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            44
        );
        expect_eq!(
            Ptr::to(&mut !(a.to_mask_type() as i32)),
            Ptr::to(&mut (b.to_mask_type() as i32)),
            i32,
            i32,
            c"~static_cast<int>(a)",
            c"static_cast<int>(b)",
            c"../../test/unittests/base/flags-unittest.cc",
            45
        );
        let c = a;
        expect_eq!(a.p(), c.p(), Flags1, Flags1, c"a", c"c", c"../../test/unittests/base/flags-unittest.cc", 47);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_flags1(c"a".p(), c"b".p(), a.p(), b.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".p(),
                        48,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            a.p(),
            Ptr::to(&mut bar(a)),
            Flags1,
            Flags1,
            c"a",
            c"bar(a)",
            c"../../test/unittests/base/flags-unittest.cc",
            49
        );
        expect_eq_2!(
            a.p(),
            Ptr::to(&mut bar(Flags1::from_flag_flag1(Flag1::Flag1All))),
            Flags1,
            Flags1,
            c"a",
            c"bar(kFlag1All)",
            c"../../test/unittests/base/flags-unittest.cc",
            50
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BasicOperations".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/flags-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/flags-unittest.cc".p(), 30),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagsTestBasicOperationsTest>(
                    TestFactoryImpl::<FlagsTestBasicOperationsTest>::new_flags_test_basic_operations_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagsTestBasicOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAGS_TEST_BASIC_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestBasicOperationsTestVtable {
    pub destroy: unsafe fn(*mut FlagsTestBasicOperationsTest),
    pub delete: unsafe fn(*mut FlagsTestBasicOperationsTest),
    pub set_up: unsafe fn(*mut FlagsTestBasicOperationsTest),
    pub tear_down: unsafe fn(*mut FlagsTestBasicOperationsTest),
    pub test_body: unsafe fn(*mut FlagsTestBasicOperationsTest),
    pub setup: unsafe fn(*mut FlagsTestBasicOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAGS_TEST_BASIC_OPERATIONS_TEST_VTABLE: rt::Const<(rt::VTable<FlagsTestBasicOperationsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FlagsTestBasicOperationsTestVtable {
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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Option_ {
    NoOptions = 0,
    Option1 = 1,
    Option2 = 2,
    AllOptions,
}

#[inline]
pub unsafe fn bitor_option(lhs: Option_, rhs: Option_) -> Options { flags::bitor(Options::from_flag_option(lhs), rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestNamespaceScopeTest {
    pub base: Test,
}

rt::derives!(FlagsTestNamespaceScopeTest, base: Test);

impl FlagsTestNamespaceScopeTest {
    pub unsafe fn test_body(&self) {
        let options = Options::new();
        options.bitxor_assign_2(Option_::NoOptions);
        options.bitor_assign_2(bitor_option(Option_::Option1, Option_::Option2));
        expect_eq_2!(
            Ptr::to(&mut Option_::AllOptions),
            Ptr::to(&mut (options.to_mask_type() as i32)),
            Option_,
            i32,
            c"foo::kAllOptions",
            c"static_cast<int>(options)",
            c"../../test/unittests/base/flags-unittest.cc",
            77
        );
    }
}

pub static FLAGS_TEST_NAMESPACE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flags_test_namespace_scope_test_test_info() {
    *FLAGS_TEST_NAMESPACE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NamespaceScope".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/flags-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/flags-unittest.cc".p(), 73),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagsTestNamespaceScopeTest>(
                    TestFactoryImpl::<FlagsTestNamespaceScopeTest>::new_flags_test_namespace_scope_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagsTestNamespaceScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAGS_TEST_NAMESPACE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestNamespaceScopeTestVtable {
    pub destroy: unsafe fn(*mut FlagsTestNamespaceScopeTest),
    pub delete: unsafe fn(*mut FlagsTestNamespaceScopeTest),
    pub set_up: unsafe fn(*mut FlagsTestNamespaceScopeTest),
    pub tear_down: unsafe fn(*mut FlagsTestNamespaceScopeTest),
    pub test_body: unsafe fn(*mut FlagsTestNamespaceScopeTest),
    pub setup: unsafe fn(*mut FlagsTestNamespaceScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAGS_TEST_NAMESPACE_SCOPE_TEST_VTABLE: rt::Const<(rt::VTable<FlagsTestNamespaceScopeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FlagsTestNamespaceScopeTestVtable {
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
pub struct Foo {
    pub _empty: u8,
}

pub type FooEnum = u32;
impl Foo {
    pub const ENUM1: FooEnum = 1;
    pub const ENUM2: FooEnum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestClassScopeTest {
    pub base: Test,
}

rt::derives!(FlagsTestClassScopeTest, base: Test);

impl FlagsTestClassScopeTest {
    pub unsafe fn test_body(&self) {
        let enums = Flags::<u32, u32, u32>::new();
        enums.bitor_assign(Foo::ENUM1);
        enums.bitor_assign(Foo::ENUM2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_foo_enum(bitand_4(enums, Foo::ENUM1)),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/base/flags-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"enums & Foo::kEnum1".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        98,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_foo_enum(bitand_4(enums, Foo::ENUM2)),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/base/flags-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"enums & Foo::kEnum2".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    99,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static FLAGS_TEST_CLASS_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_flags_test_class_scope_test_test_info() {
    *FLAGS_TEST_CLASS_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FlagsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClassScope".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/flags-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    94,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/flags-unittest.cc".p(), 94),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".p(),
                94,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFlagsTestClassScopeTest>(TestFactoryImpl::<
                    FlagsTestClassScopeTest,
                >::new_flags_test_class_scope_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FlagsTestClassScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FLAGS_TEST_CLASS_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestClassScopeTestVtable {
    pub destroy: unsafe fn(*mut FlagsTestClassScopeTest),
    pub delete: unsafe fn(*mut FlagsTestClassScopeTest),
    pub set_up: unsafe fn(*mut FlagsTestClassScopeTest),
    pub tear_down: unsafe fn(*mut FlagsTestClassScopeTest),
    pub test_body: unsafe fn(*mut FlagsTestClassScopeTest),
    pub setup: unsafe fn(*mut FlagsTestClassScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FLAGS_TEST_CLASS_SCOPE_TEST_VTABLE: rt::Const<(rt::VTable<FlagsTestClassScopeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FlagsTestClassScopeTestVtable {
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
