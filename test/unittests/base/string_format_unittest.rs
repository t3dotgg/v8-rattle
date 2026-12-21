// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/string-format-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrFormattedStringTestCombinationTest, UniquePtrFormattedStringTestEmptyTest,
    UniquePtrFormattedStringTestIntTest, UniquePtrFormattedStringTestMaxIntTest,
    UniquePtrFormattedStringTestMaxSizeTTest, UniquePtrFormattedStringTestMinIntTest,
    UniquePtrFormattedStringTestSingleStringTest, UniquePtrFormattedStringTestSizeTTest,
    UniquePtrFormattedStringTestUint32AndUint64Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleFormattedStringPart, TupleI8ArrayI32_3, TupleI8ArrayI8I32, TupleI8ArrayUsizeFormattedStringPartI8Array,
    TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart, TupleU32FormattedStringPartUsize, tuple_0,
};
use crate::lib::utility::__integer_sequence_2;
use crate::src::base::string_format::{FormattedString, FormattedStringPart};
use crate::test_::unittests::copies::lib::tuple::TupleU32FormattedStringPartU32;
use crate::test_::unittests::copies::src::base::string_format::{
    FORMATTED_STRING_FORMAT, FORMATTED_STRING_FORMAT_I32, FORMATTED_STRING_FORMAT_I8, FORMATTED_STRING_FORMAT_I8_I32,
    FORMATTED_STRING_FORMAT_U32, FORMATTED_STRING_FORMAT_USIZE, MAX_LEN_I32_STATIC, MAX_LEN_STATIC,
    MAX_LEN_USIZE_STATIC,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::StrEqualityMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2, str_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

/// Some hard-coded assumptions.
pub const MAX_PRINTED_INT_LEN: i32 = 11;

pub const MAX_PRINTED_UINT32_LEN: i32 = 10;

pub const MAX_PRINTED_UINT64_LEN: i32 = 20;

pub const MAX_PRINTED_SIZET_LEN: i32 =
    if size_of::<usize>() == size_of::<u32>() { MAX_PRINTED_UINT32_LEN } else { MAX_PRINTED_UINT64_LEN };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestEmptyTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestEmptyTest, base: Test);

impl FormattedStringTestEmptyTest {
    pub unsafe fn test_body(&self) {
        let empty = FormattedString::<tuple_0>::new();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 1], string_view, ()>(c"\"\"".p(), c"decltype(empty)::kFormat".p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]), FORMATTED_STRING_FORMAT.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        22,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            MAX_LEN_STATIC.p(),
            i32,
            i32,
            c"1",
            c"decltype(empty)::kMaxLen",
            c"../../test/unittests/base/string-format-unittest.cc",
            23
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut empty.print_to_array()).index_mut(0),
            i8,
            i8,
            c"'\\0'",
            c"empty.PrintToArray()[0]",
            c"../../test/unittests/base/string-format-unittest.cc",
            24
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    20,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                20,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestEmptyTest>(
                    TestFactoryImpl::<FormattedStringTestEmptyTest>::new_formatted_string_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestEmptyTest),
    pub delete: unsafe fn(*mut FormattedStringTestEmptyTest),
    pub set_up: unsafe fn(*mut FormattedStringTestEmptyTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestEmptyTest),
    pub test_body: unsafe fn(*mut FormattedStringTestEmptyTest),
    pub setup: unsafe fn(*mut FormattedStringTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<FormattedStringTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FormattedStringTestEmptyTestVtable {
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
pub struct FormattedStringTestSingleStringTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestSingleStringTest, base: Test);

impl FormattedStringTestSingleStringTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_i8_2::<4>(Ptr::new(rt::literal(b"foo\0")));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 3], string_view, ()>(c"\"%s\"".p(), c"decltype(message)::kFormat".p(), Ptr::new(rt::literal(b"%s\0")), FORMATTED_STRING_FORMAT_I8.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(EXPECTED_OUTPUT.p(), Ptr::to(&mut message.print_to_array()), array<i8, 4>, array<i8, 4>, c"kExpectedOutput", c"message.PrintToArray()", c"../../test/unittests/base/string-format-unittest.cc", 32);
    }
}

pub static FORMATTED_STRING_TEST_SINGLE_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_single_string_test_test_info() {
    *FORMATTED_STRING_TEST_SINGLE_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/string-format-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/string-format-unittest.cc".p(), 27), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/string-format-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestSingleStringTest>(TestFactoryImpl::<FormattedStringTestSingleStringTest>::new_formatted_string_test_single_string_test())).0).release().cast())
    };
}

pub static EXPECTED_OUTPUT: rt::Const<array<i8, 4>> = rt::Const::new(array::<i8, 4> { __elems: rt::chars(b"foo") });

impl FormattedStringTestSingleStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_SINGLE_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestSingleStringTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestSingleStringTest),
    pub delete: unsafe fn(*mut FormattedStringTestSingleStringTest),
    pub set_up: unsafe fn(*mut FormattedStringTestSingleStringTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestSingleStringTest),
    pub test_body: unsafe fn(*mut FormattedStringTestSingleStringTest),
    pub setup: unsafe fn(*mut FormattedStringTestSingleStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_SINGLE_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTestSingleStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FormattedStringTestSingleStringTestVtable {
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
pub struct FormattedStringTestIntTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestIntTest, base: Test);

impl FormattedStringTestIntTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_move::<i32>(42);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 3], string_view, ()>(c"\"%d\"".p(), c"decltype(message)::kFormat".p(), Ptr::new(rt::literal(b"%d\0")), FORMATTED_STRING_FORMAT_I32.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        37,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // +1 for null-termination.
        expect_eq!(
            Ptr::to(&mut (MAX_PRINTED_INT_LEN + 1)),
            MAX_LEN_I32_STATIC.p(),
            i32,
            i32,
            c"kMaxPrintedIntLen + 1",
            c"decltype(message)::kMaxLen",
            c"../../test/unittests/base/string-format-unittest.cc",
            39
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<StrEqualityMatcher>, t = str_eq::<3>(Ptr::new(rt::literal(b"42\0"))));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"message.PrintToArray().data()".p(),
                Ptr::to(&mut Ptr::to(&mut message.print_to_array()).data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    41,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_int_test_test_info() {
    *FORMATTED_STRING_TEST_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestIntTest>(
                    TestFactoryImpl::<FormattedStringTestIntTest>::new_formatted_string_test_int_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestIntTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestIntTest),
    pub delete: unsafe fn(*mut FormattedStringTestIntTest),
    pub set_up: unsafe fn(*mut FormattedStringTestIntTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestIntTest),
    pub test_body: unsafe fn(*mut FormattedStringTestIntTest),
    pub setup: unsafe fn(*mut FormattedStringTestIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_INT_TEST_VTABLE: rt::Const<(rt::VTable<FormattedStringTestIntTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FormattedStringTestIntTestVtable {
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
pub struct FormattedStringTestMaxIntTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestMaxIntTest, base: Test);

impl FormattedStringTestMaxIntTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_move::<i32>(i32::MAX);
        let result_arr = message.print_to_array();
        // We *nearly* used the full reserved array size (the minimum integer is still
        // one character longer)..
        expect_eq!(
            Ptr::to(&mut (FormattedString::<TupleFormattedStringPart<FormattedStringPart<i32>>>::MAX_LEN as usize)),
            Ptr::to(&mut result_arr.size()),
            usize,
            usize,
            c"size_t{decltype(message)::kMaxLen}",
            c"result_arr.size()",
            c"../../test/unittests/base/string-format-unittest.cc",
            49
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<StrEqualityMatcher>,
                t = str_eq::<11>(Ptr::new(rt::literal(b"2147483647\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"result_arr.data()".p(),
                Ptr::to(&mut result_arr.data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    50,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_MAX_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_max_int_test_test_info() {
    *FORMATTED_STRING_TEST_MAX_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxInt".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestMaxIntTest>(
                    TestFactoryImpl::<FormattedStringTestMaxIntTest>::new_formatted_string_test_max_int_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestMaxIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_MAX_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMaxIntTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestMaxIntTest),
    pub delete: unsafe fn(*mut FormattedStringTestMaxIntTest),
    pub set_up: unsafe fn(*mut FormattedStringTestMaxIntTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestMaxIntTest),
    pub test_body: unsafe fn(*mut FormattedStringTestMaxIntTest),
    pub setup: unsafe fn(*mut FormattedStringTestMaxIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_MAX_INT_TEST_VTABLE: rt::Const<(rt::VTable<FormattedStringTestMaxIntTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FormattedStringTestMaxIntTestVtable {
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
pub struct FormattedStringTestMinIntTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestMinIntTest, base: Test);

impl FormattedStringTestMinIntTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_move::<i32>(i32::MIN);
        let result_arr = message.print_to_array();
        // We used the full reserved array size.
        expect_eq!(
            Ptr::to(&mut (FormattedString::<TupleFormattedStringPart<FormattedStringPart<i32>>>::MAX_LEN as usize)),
            Ptr::to(&mut result_arr.size()),
            usize,
            usize,
            c"size_t{decltype(message)::kMaxLen}",
            c"result_arr.size()",
            c"../../test/unittests/base/string-format-unittest.cc",
            57
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<StrEqualityMatcher>,
                t = str_eq::<12>(Ptr::new(rt::literal(b"-2147483648\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"result_arr.data()".p(),
                Ptr::to(&mut result_arr.data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    58,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_MIN_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_min_int_test_test_info() {
    *FORMATTED_STRING_TEST_MIN_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MinInt".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    53,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                53,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                53,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestMinIntTest>(
                    TestFactoryImpl::<FormattedStringTestMinIntTest>::new_formatted_string_test_min_int_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestMinIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_MIN_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMinIntTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestMinIntTest),
    pub delete: unsafe fn(*mut FormattedStringTestMinIntTest),
    pub set_up: unsafe fn(*mut FormattedStringTestMinIntTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestMinIntTest),
    pub test_body: unsafe fn(*mut FormattedStringTestMinIntTest),
    pub setup: unsafe fn(*mut FormattedStringTestMinIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_MIN_INT_TEST_VTABLE: rt::Const<(rt::VTable<FormattedStringTestMinIntTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FormattedStringTestMinIntTestVtable {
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
pub struct FormattedStringTestSizeTTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestSizeTTest, base: Test);

impl FormattedStringTestSizeTTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_move::<usize>(42);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i8>, string_view, ()>(c"sizeof(size_t) == sizeof(uint32_t) ? \"%\" \"u\" : \"%\" \"l\" \"u\"".p(), c"decltype(message)::kFormat".p(), Ptr::to(&mut if size_of::<usize>() == size_of::<u32>() { c"%u".p() } else { c"%lu".p() }), FORMATTED_STRING_FORMAT_USIZE.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        64,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // +1 for null-termination.
        expect_eq!(
            Ptr::to(&mut (MAX_PRINTED_SIZET_LEN + 1)),
            MAX_LEN_USIZE_STATIC.p(),
            i32,
            i32,
            c"kMaxPrintedSizetLen + 1",
            c"decltype(message)::kMaxLen",
            c"../../test/unittests/base/string-format-unittest.cc",
            66
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<StrEqualityMatcher>, t = str_eq::<3>(Ptr::new(rt::literal(b"42\0"))));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"message.PrintToArray().data()".p(),
                Ptr::to(&mut Ptr::to(&mut message.print_to_array()).data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    68,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_SIZE_T_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_size_t_test_test_info() {
    *FORMATTED_STRING_TEST_SIZE_T_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SizeT".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    61,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                61,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                61,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestSizeTTest>(
                    TestFactoryImpl::<FormattedStringTestSizeTTest>::new_formatted_string_test_size_t_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestSizeTTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_SIZE_T_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestSizeTTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestSizeTTest),
    pub delete: unsafe fn(*mut FormattedStringTestSizeTTest),
    pub set_up: unsafe fn(*mut FormattedStringTestSizeTTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestSizeTTest),
    pub test_body: unsafe fn(*mut FormattedStringTestSizeTTest),
    pub setup: unsafe fn(*mut FormattedStringTestSizeTTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_SIZE_T_TEST_VTABLE: rt::Const<(rt::VTable<FormattedStringTestSizeTTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FormattedStringTestSizeTTestVtable {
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
pub struct FormattedStringTestMaxSizeTTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestMaxSizeTTest, base: Test);

impl FormattedStringTestMaxSizeTTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new().shl_move::<usize>(usize::MAX);
        let result_arr = message.print_to_array();
        // We used the full reserved array size.
        expect_eq!(
            Ptr::to(&mut (FormattedString::<TupleFormattedStringPart<FormattedStringPart<usize>>>::MAX_LEN as usize)),
            Ptr::to(&mut result_arr.size_2()),
            usize,
            usize,
            c"size_t{decltype(message)::kMaxLen}",
            c"result_arr.size()",
            c"../../test/unittests/base/string-format-unittest.cc",
            75
        );
        let max_size_t_str = c"18446744073709551615".p();
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<StrEqualityMatcher>, t = gmock_matchers::str_eq(max_size_t_str));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"result_arr.data()".p(),
                Ptr::to(&mut result_arr.data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    78,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_max_size_t_test_test_info() {
    *FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxSizeT".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestMaxSizeTTest>(
                    TestFactoryImpl::<FormattedStringTestMaxSizeTTest>::new_formatted_string_test_max_size_t_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestMaxSizeTTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMaxSizeTTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestMaxSizeTTest),
    pub delete: unsafe fn(*mut FormattedStringTestMaxSizeTTest),
    pub set_up: unsafe fn(*mut FormattedStringTestMaxSizeTTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestMaxSizeTTest),
    pub test_body: unsafe fn(*mut FormattedStringTestMaxSizeTTest),
    pub setup: unsafe fn(*mut FormattedStringTestMaxSizeTTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTestMaxSizeTTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FormattedStringTestMaxSizeTTestVtable {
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
pub struct FormattedStringTestCombinationTest {
    pub base: Test,
}

rt::derives!(FormattedStringTestCombinationTest, base: Test);

impl FormattedStringTestCombinationTest {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new()
            .shl_i8_2::<10>(Ptr::new(rt::literal(b"Expected \0")))
            .shl::<_, TupleI8ArrayI32_3, ()>(11)
            .shl_i8::<6, TupleI8ArrayI8I32, __integer_sequence_2>(Ptr::new(rt::literal(b" got \0")))
            .shl::<usize, TupleI8ArrayUsizeFormattedStringPartI8Array, ()>(42)
            .shl_i8::<2, TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart, ()>(Ptr::new(rt::literal(b"!\0")));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i8>, string_view, ()>(c"sizeof(size_t) == sizeof(uint32_t) ? \"%s%d%s%\" \"u\" \"%s\" : \"%s%d%s%\" \"l\" \"u\" \"%s\"".p(), c"decltype(message)::kFormat".p(), Ptr::to(&mut if size_of::<usize>() == size_of::<u32>() { c"%s%d%s%u%s".p() } else { c"%s%d%s%lu%s".p() }), FORMATTED_STRING_FORMAT_I8_I32.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        86,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let expected_array_len: usize = 15usize
            .wrapping_add(MAX_PRINTED_INT_LEN as usize)
            .wrapping_add(MAX_PRINTED_SIZET_LEN as usize)
            .wrapping_add(1);
        expect_eq!(
            expected_array_len.p(),
            Ptr::to(
                &mut (FormattedString::<TupleI8ArrayUsizeFormattedStringPartI8FormattedStringPart>::MAX_LEN as usize)
            ),
            usize,
            usize,
            c"expected_array_len",
            c"size_t{decltype(message)::kMaxLen}",
            c"../../test/unittests/base/string-format-unittest.cc",
            89
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<StrEqualityMatcher>,
                t = str_eq::<20>(Ptr::new(rt::literal(b"Expected 11 got 42!\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"message.PrintToArray().data()".p(),
                Ptr::to(&mut Ptr::to(&mut message.print_to_array()).data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    92,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_COMBINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_combination_test_test_info() {
    *FORMATTED_STRING_TEST_COMBINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Combination".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/string-format-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestCombinationTest>(
                    TestFactoryImpl::<FormattedStringTestCombinationTest>::new_formatted_string_test_combination_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FormattedStringTestCombinationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_COMBINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestCombinationTestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestCombinationTest),
    pub delete: unsafe fn(*mut FormattedStringTestCombinationTest),
    pub set_up: unsafe fn(*mut FormattedStringTestCombinationTest),
    pub tear_down: unsafe fn(*mut FormattedStringTestCombinationTest),
    pub test_body: unsafe fn(*mut FormattedStringTestCombinationTest),
    pub setup: unsafe fn(*mut FormattedStringTestCombinationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_COMBINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTestCombinationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FormattedStringTestCombinationTestVtable {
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
pub struct FormattedStringTestUint32AndUint64Test {
    pub base: Test,
}

rt::derives!(FormattedStringTestUint32AndUint64Test, base: Test);

impl FormattedStringTestUint32AndUint64Test {
    pub unsafe fn test_body(&self) {
        let message = FormattedString::<tuple_0>::new()
            .shl_move::<u32>(1)
            .shl_i8::<5, TupleU32FormattedStringPartU32, ()>(Ptr::new(rt::literal(b" != \0")))
            .shl::<usize, TupleU32FormattedStringPartUsize, __integer_sequence_2>(2);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 8], string_view, ()>(c"\"%\" \"u\" \"%s%\" \"l\" \"u\"".p(), c"decltype(message)::kFormat".p(), Ptr::new(rt::literal(b"%u%s%lu\0")), FORMATTED_STRING_FORMAT_U32.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".p(),
                        97,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let expected_array_len = (MAX_PRINTED_UINT32_LEN + 4 + MAX_PRINTED_UINT64_LEN + 1) as usize;
        expect_eq!(
            expected_array_len.p(),
            Ptr::to(&mut (FormattedString::<TupleU32FormattedStringPartUsize>::MAX_LEN as usize)),
            usize,
            usize,
            c"expected_array_len",
            c"size_t{decltype(message)::kMaxLen}",
            c"../../test/unittests/base/string-format-unittest.cc",
            100
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(PolymorphicMatcher<StrEqualityMatcher>, t = str_eq::<7>(Ptr::new(rt::literal(b"1 != 2\0"))));
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StrEqualityMatcher>>(t)
            );
            t_2.call_2::<Ptr<i8>, (), (), 0>(
                gtest_ar.p(),
                c"message.PrintToArray().data()".p(),
                Ptr::to(&mut Ptr::to(&mut message.print_to_array()).data_mut()),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/string-format-unittest.cc".p(),
                    102,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_uint32_and_uint64_test_test_info() {
    *FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FormattedStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"Uint32AndUint64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/string-format-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/string-format-unittest.cc".p(), 95), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/string-format-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFormattedStringTestUint32AndUint64Test>(TestFactoryImpl::<FormattedStringTestUint32AndUint64Test>::new_formatted_string_test_uint32_and_uint64_test())).0).release().cast())
    };
}

impl FormattedStringTestUint32AndUint64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestUint32AndUint64TestVtable {
    pub destroy: unsafe fn(*mut FormattedStringTestUint32AndUint64Test),
    pub delete: unsafe fn(*mut FormattedStringTestUint32AndUint64Test),
    pub set_up: unsafe fn(*mut FormattedStringTestUint32AndUint64Test),
    pub tear_down: unsafe fn(*mut FormattedStringTestUint32AndUint64Test),
    pub test_body: unsafe fn(*mut FormattedStringTestUint32AndUint64Test),
    pub setup: unsafe fn(*mut FormattedStringTestUint32AndUint64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTestUint32AndUint64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FormattedStringTestUint32AndUint64TestVtable {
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
