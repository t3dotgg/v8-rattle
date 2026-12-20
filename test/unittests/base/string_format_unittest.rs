// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/string-format-unittest.cc

use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrFormattedStringTestCombinationTest, UniquePtrFormattedStringTestEmptyTest,
    UniquePtrFormattedStringTestIntTest, UniquePtrFormattedStringTestMaxIntTest,
    UniquePtrFormattedStringTestMaxSizeTTest, UniquePtrFormattedStringTestMinIntTest,
    UniquePtrFormattedStringTestSingleStringTest, UniquePtrFormattedStringTestSizeTTest,
    UniquePtrFormattedStringTestUint32AndUint64Test, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::string_format::{
    FormattedStringI32, FormattedStringI8I32, FormattedStringI8I32I8, FormattedStringI8I32I8_2,
    FormattedStringI8I32I8_3, FormattedStringI8_2, FormattedStringI8_3, FormattedStringU32, FormattedStringU32I8,
    FormattedStringU32I8Usize, FormattedStringUsize, FormattedString_4,
};
use crate::test_::unittests::copies::src::base::string_format::{
    FORMATTED_STRING_FORMAT, FORMATTED_STRING_FORMAT_I32, FORMATTED_STRING_FORMAT_I8, FORMATTED_STRING_FORMAT_I8_I32,
    FORMATTED_STRING_FORMAT_U32, FORMATTED_STRING_FORMAT_USIZE, MAX_LEN_I32_STATIC, MAX_LEN_STATIC,
    MAX_LEN_USIZE_STATIC,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::StrEqualityMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_3, str_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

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

impl FormattedStringTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let empty = FormattedString_4::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 1], basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"decltype(empty)::kFormat".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                FORMATTED_STRING_FORMAT.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"decltype(empty)::kMaxLen".as_ptr(),
                &1,
                MAX_LEN_STATIC.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i8, i8>(
                &raw mut gtest_ar,
                c"'\\0'".as_ptr(),
                c"empty.PrintToArray()[0]".as_ptr(),
                &0,
                array::<i8, 1>::index(&mut FormattedString_4::print_to_array(&raw const empty), 0),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        24,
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
        rt::temp!(t_4, UniquePtrFormattedStringTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrFormattedStringTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestEmptyTest>>(
                    TestFactoryImplVtable::<FormattedStringTestEmptyTest>::new_formatted_string_test_empty_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FormattedStringTestEmptyTestVtable {
            destroy: FormattedStringTestEmptyTest::destroy,
            delete: |p0| unsafe {
                FormattedStringTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FormattedStringTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestSingleStringTest {
    pub base: Test,
}

impl FormattedStringTestSingleStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl_i8::<4>(&FormattedString_4::new(), rt::literal(b"foo\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 3], basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"\"%s\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                rt::literal(b"%s\0"),
                FORMATTED_STRING_FORMAT_I8.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<array<i8, 4>, array<i8, 4>>(
                &raw mut gtest_ar,
                c"kExpectedOutput".as_ptr(),
                c"message.PrintToArray()".as_ptr(),
                EXPECTED_OUTPUT.p(),
                &FormattedStringI8_3::print_to_array(&raw const message),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_SINGLE_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_single_string_test_test_info() {
    *FORMATTED_STRING_TEST_SINGLE_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestSingleStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SingleString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrFormattedStringTestSingleStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestSingleStringTest>>(TestFactoryImplVtable::<FormattedStringTestSingleStringTest>::new_formatted_string_test_single_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EXPECTED_OUTPUT: rt::Const<array<i8, 4>> = rt::Const::new(array::<i8, 4> { __elems: rt::chars(b"foo") });

impl FormattedStringTestSingleStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_SINGLE_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FormattedStringTestSingleStringTestVtable {
        destroy: FormattedStringTestSingleStringTest::destroy,
        delete: |p0| unsafe {
            FormattedStringTestSingleStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FormattedStringTestSingleStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestIntTest {
    pub base: Test,
}

impl FormattedStringTestIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl::<i32>(&FormattedString_4::new(), 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 3], basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"\"%d\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                rt::literal(b"%d\0"),
                FORMATTED_STRING_FORMAT_I32.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // +1 for null-termination.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kMaxPrintedIntLen + 1".as_ptr(),
                c"decltype(message)::kMaxLen".as_ptr(),
                &(MAX_PRINTED_INT_LEN + 1),
                MAX_LEN_I32_STATIC.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<3>(t.p(), rt::literal(b"42\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &array::<i8, 12>::data(&mut FormattedStringI32::print_to_array(&raw const message)),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_int_test_test_info() {
    *FORMATTED_STRING_TEST_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrFormattedStringTestIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestIntTest>>(
                    TestFactoryImplVtable::<FormattedStringTestIntTest>::new_formatted_string_test_int_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FormattedStringTestIntTestVtable {
            destroy: FormattedStringTestIntTest::destroy,
            delete: |p0| unsafe {
                FormattedStringTestIntTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FormattedStringTestIntTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMaxIntTest {
    pub base: Test,
}

impl FormattedStringTestMaxIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl::<i32>(&FormattedString_4::new(), i32::MAX);
        let mut result_arr = FormattedStringI32::print_to_array(&raw const message);
        // We *nearly* used the full reserved array size (the minimum integer is still
        // one character longer)..
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedStringI32::MAX_LEN as usize),
                &result_arr.size(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<11>(t.p(), rt::literal(b"2147483647\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result_arr.data()".as_ptr(),
                    &array::<i8, 12>::data(&raw mut result_arr),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_MAX_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_max_int_test_test_info() {
    *FORMATTED_STRING_TEST_MAX_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestMaxIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrFormattedStringTestMaxIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestMaxIntTest>>(
                    TestFactoryImplVtable::<FormattedStringTestMaxIntTest>::new_formatted_string_test_max_int_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestMaxIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_MAX_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FormattedStringTestMaxIntTestVtable {
            destroy: FormattedStringTestMaxIntTest::destroy,
            delete: |p0| unsafe {
                FormattedStringTestMaxIntTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FormattedStringTestMaxIntTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMinIntTest {
    pub base: Test,
}

impl FormattedStringTestMinIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl::<i32>(&FormattedString_4::new(), i32::MIN);
        let mut result_arr = FormattedStringI32::print_to_array(&raw const message);
        // We used the full reserved array size.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedStringI32::MAX_LEN as usize),
                &result_arr.size(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<12>(t.p(), rt::literal(b"-2147483648\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result_arr.data()".as_ptr(),
                    &array::<i8, 12>::data(&raw mut result_arr),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_MIN_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_min_int_test_test_info() {
    *FORMATTED_STRING_TEST_MIN_INT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestMinIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MinInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                53,
            ),
            UniquePtrFormattedStringTestMinIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestMinIntTest>>(
                    TestFactoryImplVtable::<FormattedStringTestMinIntTest>::new_formatted_string_test_min_int_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestMinIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_MIN_INT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FormattedStringTestMinIntTestVtable {
            destroy: FormattedStringTestMinIntTest::destroy,
            delete: |p0| unsafe {
                FormattedStringTestMinIntTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FormattedStringTestMinIntTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestSizeTTest {
    pub base: Test,
}

impl FormattedStringTestSizeTTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl::<usize>(&FormattedString_4::new(), 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i8, basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"sizeof(size_t) == sizeof(uint32_t) ? \"%\" \"u\" : \"%\" \"l\" \"u\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                &if size_of::<usize>() == size_of::<u32>() { c"%u".as_ptr() } else { c"%lu".as_ptr() },
                FORMATTED_STRING_FORMAT_USIZE.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // +1 for null-termination.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kMaxPrintedSizetLen + 1".as_ptr(),
                c"decltype(message)::kMaxLen".as_ptr(),
                &(MAX_PRINTED_SIZET_LEN + 1),
                MAX_LEN_USIZE_STATIC.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<3>(t.p(), rt::literal(b"42\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &array::<i8, 21>::data(&mut FormattedStringUsize::print_to_array(&raw const message)),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_SIZE_T_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_size_t_test_test_info() {
    *FORMATTED_STRING_TEST_SIZE_T_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestSizeTTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SizeT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                61,
            ),
            UniquePtrFormattedStringTestSizeTTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestSizeTTest>>(
                    TestFactoryImplVtable::<FormattedStringTestSizeTTest>::new_formatted_string_test_size_t_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestSizeTTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_SIZE_T_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FormattedStringTestSizeTTestVtable {
            destroy: FormattedStringTestSizeTTest::destroy,
            delete: |p0| unsafe {
                FormattedStringTestSizeTTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FormattedStringTestSizeTTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestMaxSizeTTest {
    pub base: Test,
}

impl FormattedStringTestMaxSizeTTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedString_4::shl::<usize>(&FormattedString_4::new(), usize::MAX);
        let mut result_arr = FormattedStringUsize::print_to_array(&raw const message);
        // We used the full reserved array size.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedStringUsize::MAX_LEN as usize),
                &array::<i8, 21>::size_2(&raw const result_arr),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let max_size_t_str: *const i8 = c"18446744073709551615".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    gmock_matchers::str_eq(t.p(), max_size_t_str);
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result_arr.data()".as_ptr(),
                    &array::<i8, 21>::data(&raw mut result_arr),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_max_size_t_test_test_info() {
    *FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestMaxSizeTTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxSizeT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrFormattedStringTestMaxSizeTTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestMaxSizeTTest>>(
                    TestFactoryImplVtable::<FormattedStringTestMaxSizeTTest>::new_formatted_string_test_max_size_t_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestMaxSizeTTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_MAX_SIZE_T_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FormattedStringTestMaxSizeTTestVtable {
        destroy: FormattedStringTestMaxSizeTTest::destroy,
        delete: |p0| unsafe {
            FormattedStringTestMaxSizeTTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FormattedStringTestMaxSizeTTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestCombinationTest {
    pub base: Test,
}

impl FormattedStringTestCombinationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedStringI8I32I8_2::shl(
            &FormattedStringI8I32I8_3::shl::<usize>(
                &FormattedStringI8I32::shl::<6>(
                    &FormattedStringI8_2::shl::<i32>(
                        &FormattedString_4::shl_i8::<10>(&FormattedString_4::new(), rt::literal(b"Expected \0")),
                        11,
                    ),
                    rt::literal(b" got \0"),
                ),
                42,
            ),
            rt::literal(b"!\0"),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i8, basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"sizeof(size_t) == sizeof(uint32_t) ? \"%s%d%s%\" \"u\" \"%s\" : \"%s%d%s%\" \"l\" \"u\" \"%s\""
                    .as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                &if size_of::<usize>() == size_of::<u32>() { c"%s%d%s%u%s".as_ptr() } else { c"%s%d%s%lu%s".as_ptr() },
                FORMATTED_STRING_FORMAT_I8_I32.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_array_len: usize = 15usize
            .wrapping_add(MAX_PRINTED_INT_LEN as usize)
            .wrapping_add(MAX_PRINTED_SIZET_LEN as usize)
            .wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_array_len".as_ptr(),
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                &raw const expected_array_len,
                &(FormattedStringI8I32I8::MAX_LEN as usize),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<20>(t.p(), rt::literal(b"Expected 11 got 42!\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &array::<i8, 47>::data(&mut FormattedStringI8I32I8::print_to_array(&raw const message)),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_COMBINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_combination_test_test_info() {
    *FORMATTED_STRING_TEST_COMBINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestCombinationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Combination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrFormattedStringTestCombinationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestCombinationTest>>(TestFactoryImplVtable::<FormattedStringTestCombinationTest>::new_formatted_string_test_combination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestCombinationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FORMATTED_STRING_TEST_COMBINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FormattedStringTestCombinationTestVtable {
        destroy: FormattedStringTestCombinationTest::destroy,
        delete: |p0| unsafe {
            FormattedStringTestCombinationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FormattedStringTestCombinationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTestUint32AndUint64Test {
    pub base: Test,
}

impl FormattedStringTestUint32AndUint64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let message = FormattedStringU32I8::shl_usize(
            &FormattedStringU32::shl_i8(
                &FormattedString_4::shl::<u32>(&FormattedString_4::new(), 1),
                rt::literal(b" != \0"),
            ),
            2,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 8], basic_string_view<i8, CharTraitsI8>>(
                &raw mut gtest_ar,
                c"\"%\" \"u\" \"%s%\" \"l\" \"u\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                rt::literal(b"%u%s%lu\0"),
                FORMATTED_STRING_FORMAT_U32.p(),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_array_len = (MAX_PRINTED_UINT32_LEN + 4 + MAX_PRINTED_UINT64_LEN + 1) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_array_len".as_ptr(),
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                &raw const expected_array_len,
                &(FormattedStringU32I8Usize::MAX_LEN as usize),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<StrEqualityMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StrEqualityMatcher>>(t_2.p(), {
                    str_eq::<7>(t.p(), rt::literal(b"1 != 2\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::call::<
                    *mut i8,
                    PolymorphicMatcher<StrEqualityMatcher>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &array::<i8, 35>::data(&mut FormattedStringU32I8Usize::print_to_array(&raw const message)),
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
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_formatted_string_test_uint32_and_uint64_test_test_info() {
    *FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFormattedStringTestUint32AndUint64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Uint32AndUint64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrFormattedStringTestUint32AndUint64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FormattedStringTestUint32AndUint64Test>>(TestFactoryImplVtable::<FormattedStringTestUint32AndUint64Test>::new_formatted_string_test_uint32_and_uint64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTestUint32AndUint64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FORMATTED_STRING_TEST_UINT32_AND_UINT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: FormattedStringTestUint32AndUint64TestVtable {
        destroy: FormattedStringTestUint32AndUint64Test::destroy,
        delete: |p0| unsafe {
            FormattedStringTestUint32AndUint64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FormattedStringTestUint32AndUint64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
