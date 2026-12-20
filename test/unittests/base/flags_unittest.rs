// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/flags-unittest.cc

use crate::lib::memory::{
    UniquePtrFlagsTestBasicOperationsTest, UniquePtrFlagsTestClassScopeTest, UniquePtrFlagsTestNamespaceScopeTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags;
use crate::src::base::flags::{Flags, FlagsFooEnum, bitand_4};
use crate::test_::unittests::copies::src::base::flags::bitand;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_flags1;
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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flag1 {
    Flag1None = 0,
    Flag1First = 1 << 1,
    Flag1Second = 1 << 2,
    Flag1All = 6,
}

#[inline]
pub unsafe fn bitor(lhs: Flag1, rhs: Flag1) -> Flags<Flag1, u32> {
    flags::bitor::<Flag1, u32>(<Flags<Flag1, u32>>::from_flag_flag1(lhs), rhs)
}

pub unsafe fn bar(flags1: Flags<Flag1, u32>) -> Flags<Flag1, u32> { flags1 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestBasicOperationsTest {
    pub base: Test,
}

impl FlagsTestBasicOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut a = <Flags<Flag1, u32>>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1None".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1None,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        <Flags<Flag1, u32>>::bitor_assign(&raw mut a, Flag1::Flag1First);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1First".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1First,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        a = flags::bitor::<Flag1, u32>(a, Flag1::Flag1Second);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1All,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        <Flags<Flag1, u32>>::bitand_assign(&raw mut a, Flag1::Flag1Second);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1Second".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1Second,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        a = bitand(Flag1::Flag1None, a);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1None".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1None,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        <Flags<Flag1, u32>>::bitxor_assign(&raw mut a, bitor(Flag1::Flag1All, Flag1::Flag1None));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1All,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        let b = a.bitnot();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flag1, i32>(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &Flag1::Flag1All,
                &(a.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"~static_cast<int>(a)".as_ptr(),
                c"static_cast<int>(b)".as_ptr(),
                &!(a.to_u32() as i32),
                &(b.to_u32() as i32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        let c = a;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<Flag1, u32>, Flags<Flag1, u32>>(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"c".as_ptr(),
                &raw const a,
                &raw const c,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_flags1(&raw mut gtest_ar, c"a".as_ptr(), c"b".as_ptr(), &raw const a, &raw const b);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<Flag1, u32>, Flags<Flag1, u32>>(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"bar(a)".as_ptr(),
                &raw const a,
                &bar(a),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Flags<Flag1, u32>, Flags<Flag1, u32>>(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"bar(kFlag1All)".as_ptr(),
                &raw const a,
                &bar(<Flags<Flag1, u32>>::from_flag_flag1(Flag1::Flag1All)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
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
        rt::temp!(t_4, UniquePtrFlagsTestBasicOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BasicOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrFlagsTestBasicOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagsTestBasicOperationsTest>>(
                    TestFactoryImplVtable::<FlagsTestBasicOperationsTest>::new_flags_test_basic_operations_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTestBasicOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAGS_TEST_BASIC_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FlagsTestBasicOperationsTestVtable {
            destroy: FlagsTestBasicOperationsTest::destroy,
            delete: |p0| unsafe {
                FlagsTestBasicOperationsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagsTestBasicOperationsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
pub unsafe fn bitor_option(lhs: Option_, rhs: Option_) -> Flags<Option_, u32> {
    flags::bitor::<Option_, u32>(<Flags<Option_, u32>>::from_flag_option(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTestNamespaceScopeTest {
    pub base: Test,
}

impl FlagsTestNamespaceScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut options = <Flags<Option_, u32>>::new();
        <Flags<Option_, u32>>::bitxor_assign_2(&raw mut options, Option_::NoOptions);
        <Flags<Option_, u32>>::bitor_assign_2(&raw mut options, bitor_option(Option_::Option1, Option_::Option2));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Option_, i32>(
                &raw mut gtest_ar,
                c"foo::kAllOptions".as_ptr(),
                c"static_cast<int>(options)".as_ptr(),
                &Option_::AllOptions,
                &(options.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FLAGS_TEST_NAMESPACE_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flags_test_namespace_scope_test_test_info() {
    *FLAGS_TEST_NAMESPACE_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagsTestNamespaceScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NamespaceScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrFlagsTestNamespaceScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FlagsTestNamespaceScopeTest>>(
                    TestFactoryImplVtable::<FlagsTestNamespaceScopeTest>::new_flags_test_namespace_scope_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTestNamespaceScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAGS_TEST_NAMESPACE_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FlagsTestNamespaceScopeTestVtable {
            destroy: FlagsTestNamespaceScopeTest::destroy,
            delete: |p0| unsafe {
                FlagsTestNamespaceScopeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagsTestNamespaceScopeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl FlagsTestClassScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut enums = FlagsFooEnum::new();
        FlagsFooEnum::bitor_assign(&raw mut enums, Foo::ENUM1);
        FlagsFooEnum::bitor_assign(&raw mut enums, Foo::ENUM2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_foo_enum(bitand_4::<FooEnum, u32>(enums, Foo::ENUM1)),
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
                            __data: c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            __size: 43,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"enums & Foo::kEnum1".as_ptr(),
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
                    assertion_result: AssertionResult::from_foo_enum(bitand_4::<FooEnum, u32>(enums, Foo::ENUM2)),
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
                            __data: c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            __size: 43,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"enums & Foo::kEnum2".as_ptr(),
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

pub static FLAGS_TEST_CLASS_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_flags_test_class_scope_test_test_info() {
    *FLAGS_TEST_CLASS_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFlagsTestClassScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClassScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrFlagsTestClassScopeTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<FlagsTestClassScopeTest>>(TestFactoryImplVtable::<
                        FlagsTestClassScopeTest,
                    >::new_flags_test_class_scope_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTestClassScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FLAGS_TEST_CLASS_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FlagsTestClassScopeTestVtable {
            destroy: FlagsTestClassScopeTest::destroy,
            delete: |p0| unsafe {
                FlagsTestClassScopeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FlagsTestClassScopeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
