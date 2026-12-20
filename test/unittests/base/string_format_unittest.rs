// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/string-format-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_419d_c419d, make_unique_T_712, unique_ptr_1a94, unique_ptr_2f96, unique_ptr_5408, unique_ptr_5ccd,
    unique_ptr_6621, unique_ptr_9ca2, unique_ptr_d1b9, unique_ptr_d68b,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::base::string_format::{
    FormattedString_i32, FormattedString_i8_array_i32, FormattedString_i8_array_i32_84de,
    FormattedString_i8_array_i32_i8_array, FormattedString_i8_array_i32_i8_array_usize, FormattedString_u32,
    FormattedString_u32_i8_array, FormattedString_u32_i8_array_usize, FormattedString_usize,
    base_FormattedString_04b8e, base_FormattedString_i8_array_8be71, base_FormattedString_i8_array_93eb6,
};
use crate::test_::unittests::copies::src::base::string_format::{
    FormattedString_i32_kFormat, FormattedString_i32_kMaxLen_, FormattedString_i8_array_i32_84de_kFormat,
    FormattedString_i8_array_kFormat, FormattedString_kFormat, FormattedString_kMaxLen_,
    FormattedString_u32_i8_array_usize_kFormat, FormattedString_usize_kFormat, FormattedString_usize_kMaxLen_,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MakePredicateFormatterFromMatcher_6138, StrEq_const_i8_ptr, StrEqualityMatcher_string,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, StrEq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

/// Some hard-coded assumptions.
pub const kMaxPrintedIntLen: i32 = 11;

pub const kMaxPrintedUint32Len: i32 = 10;

pub const kMaxPrintedUint64Len: i32 = 20;

pub const kMaxPrintedSizetLen: i32 =
    if size_of::<usize>() == size_of::<u32>() { kMaxPrintedUint32Len } else { kMaxPrintedUint64Len };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_Empty_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_Empty_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_Empty_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_Empty_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_Empty_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<FormattedStringTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FormattedStringTest_Empty_Test_vtable {
            destroy: FormattedStringTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                FormattedStringTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FormattedStringTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FormattedStringTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let empty = base_FormattedString_04b8e::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415::<1>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"decltype(empty)::kFormat".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                FormattedString_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"decltype(empty)::kMaxLen".as_ptr(),
                &1,
                FormattedString_kMaxLen_.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_f8d31(
                &raw mut gtest_ar,
                c"'\\0'".as_ptr(),
                c"empty.PrintToArray()[0]".as_ptr(),
                &0,
                __Cr_array_b7f31::<i8, 1>::op_index(&mut base_FormattedString_04b8e::PrintToArray(&raw const empty), 0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static FormattedStringTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_Empty_Test_test_info_() {
    *FormattedStringTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5408);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_5408::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_Empty_Test>>(TestFactoryImpl::<
                    FormattedStringTest_Empty_Test,
                >::internal_new_3ccf1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_SingleString_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_SingleString_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_SingleString_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_SingleString_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_SingleString_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_SingleString_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_SingleString_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_SingleString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_SingleString_Test_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTest_SingleString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FormattedStringTest_SingleString_Test_vtable {
        destroy: FormattedStringTest_SingleString_Test::dtor,
        delete: |p0| unsafe {
            FormattedStringTest_SingleString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FormattedStringTest_SingleString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FormattedStringTest_SingleString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_SingleString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl_i8_array_ref::<4>(
            &base_FormattedString_04b8e::new(),
            c"foo".as_ptr() as *const [i8; 4],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415::<3>(
                &raw mut gtest_ar,
                c"\"%s\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                c"%s".as_ptr() as *const [i8; 3],
                FormattedString_i8_array_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_array_i8_4_array_i8_4(
                &raw mut gtest_ar,
                c"kExpectedOutput".as_ptr(),
                c"message.PrintToArray()".as_ptr(),
                FormattedStringTest_SingleString_Test_TestBody_kExpectedOutput.p(),
                &base_FormattedString_i8_array_93eb6::base_PrintToArray_const_0c62c(&raw const message),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static FormattedStringTest_SingleString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_SingleString_Test_test_info_() {
    *FormattedStringTest_SingleString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f96);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_2f96::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FormattedStringTest_SingleString_Test>>(TestFactoryImpl::<
                        FormattedStringTest_SingleString_Test,
                    >::internal_new_763e8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_SingleString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static FormattedStringTest_SingleString_Test_TestBody_kExpectedOutput: rt::Const<__Cr_array_b7f31<i8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 4> { __elems_: rt::chars(b"foo") });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Int_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Int_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_Int_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_Int_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_Int_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_Int_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_Int_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_Int_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_Int_Test_VTABLE: rt::Const<(rt::VTable<FormattedStringTest_Int_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FormattedStringTest_Int_Test_vtable {
            destroy: FormattedStringTest_Int_Test::dtor,
            delete: |p0| unsafe {
                FormattedStringTest_Int_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FormattedStringTest_Int_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FormattedStringTest_Int_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_Int_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl::<i32>(&base_FormattedString_04b8e::new(), 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415::<3>(
                &raw mut gtest_ar,
                c"\"%d\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                c"%d".as_ptr() as *const [i8; 3],
                FormattedString_i32_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // +1 for null-termination.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kMaxPrintedIntLen + 1".as_ptr(),
                c"decltype(message)::kMaxLen".as_ptr(),
                &(kMaxPrintedIntLen + 1),
                FormattedString_i32_kMaxLen_.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_7.p(), {
                    StrEq::<3>(t_8.p(), c"42".as_ptr() as *const [i8; 3]);
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 12>::data(&mut FormattedString_i32::base_PrintToArray_const_d41a9(
                        &raw const message,
                    )),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static FormattedStringTest_Int_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_Int_Test_test_info_() {
    *FormattedStringTest_Int_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6621);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_6621::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_Int_Test>>(TestFactoryImpl::<
                    FormattedStringTest_Int_Test,
                >::internal_new_46bba(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_Int_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MaxInt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MaxInt_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_MaxInt_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_MaxInt_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_MaxInt_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_MaxInt_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_MaxInt_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_MaxInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_MaxInt_Test_VTABLE: rt::Const<(rt::VTable<FormattedStringTest_MaxInt_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FormattedStringTest_MaxInt_Test_vtable {
            destroy: FormattedStringTest_MaxInt_Test::dtor,
            delete: |p0| unsafe {
                FormattedStringTest_MaxInt_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FormattedStringTest_MaxInt_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FormattedStringTest_MaxInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_MaxInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl::<i32>(&base_FormattedString_04b8e::new(), i32::MAX);
        let mut result_arr = FormattedString_i32::base_PrintToArray_const_d41a9(&raw const message);
        // We *nearly* used the full reserved array size (the minimum integer is still
        // one character longer)..
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedString_i32::base_kMaxLen_7b9e2 as usize),
                &result_arr.__Cr_size_const_2ee19(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_5.p(), {
                    StrEq::<11>(t_6.p(), c"2147483647".as_ptr() as *const [i8; 11]);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"result_arr.data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 12>::data(&raw mut result_arr),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static FormattedStringTest_MaxInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_MaxInt_Test_test_info_() {
    *FormattedStringTest_MaxInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_d1b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_MaxInt_Test>>(TestFactoryImpl::<
                    FormattedStringTest_MaxInt_Test,
                >::internal_new_4fc53(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_MaxInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MinInt_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MinInt_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_MinInt_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_MinInt_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_MinInt_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_MinInt_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_MinInt_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_MinInt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_MinInt_Test_VTABLE: rt::Const<(rt::VTable<FormattedStringTest_MinInt_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FormattedStringTest_MinInt_Test_vtable {
            destroy: FormattedStringTest_MinInt_Test::dtor,
            delete: |p0| unsafe {
                FormattedStringTest_MinInt_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FormattedStringTest_MinInt_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FormattedStringTest_MinInt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_MinInt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl::<i32>(&base_FormattedString_04b8e::new(), i32::MIN);
        let mut result_arr = FormattedString_i32::base_PrintToArray_const_d41a9(&raw const message);
        // We used the full reserved array size.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedString_i32::base_kMaxLen_7b9e2 as usize),
                &result_arr.__Cr_size_const_2ee19(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_5.p(), {
                    StrEq::<12>(t_6.p(), c"-2147483648".as_ptr() as *const [i8; 12]);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"result_arr.data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 12>::data(&raw mut result_arr),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static FormattedStringTest_MinInt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_MinInt_Test_test_info_() {
    *FormattedStringTest_MinInt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a94);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                53,
            ),
            unique_ptr_1a94::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_MinInt_Test>>(TestFactoryImpl::<
                    FormattedStringTest_MinInt_Test,
                >::internal_new_a7934(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_MinInt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_SizeT_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_SizeT_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_SizeT_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_SizeT_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_SizeT_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_SizeT_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_SizeT_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_SizeT_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_SizeT_Test_VTABLE: rt::Const<(rt::VTable<FormattedStringTest_SizeT_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FormattedStringTest_SizeT_Test_vtable {
            destroy: FormattedStringTest_SizeT_Test::dtor,
            delete: |p0| unsafe {
                FormattedStringTest_SizeT_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FormattedStringTest_SizeT_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FormattedStringTest_SizeT_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_SizeT_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl::<usize>(&base_FormattedString_04b8e::new(), 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_string_view(
                &raw mut gtest_ar,
                c"sizeof(size_t) == sizeof(uint32_t) ? \"%\" \"u\" : \"%\" \"l\" \"u\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                &if size_of::<usize>() == size_of::<u32>() { c"%u".as_ptr() } else { c"%lu".as_ptr() },
                FormattedString_usize_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // +1 for null-termination.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kMaxPrintedSizetLen + 1".as_ptr(),
                c"decltype(message)::kMaxLen".as_ptr(),
                &(kMaxPrintedSizetLen + 1),
                FormattedString_usize_kMaxLen_.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_7.p(), {
                    StrEq::<3>(t_8.p(), c"42".as_ptr() as *const [i8; 3]);
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 21>::data(&mut FormattedString_usize::base_PrintToArray_const_5e898(
                        &raw const message,
                    )),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static FormattedStringTest_SizeT_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_SizeT_Test_test_info_() {
    *FormattedStringTest_SizeT_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d68b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SizeT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                61,
            ),
            unique_ptr_d68b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_SizeT_Test>>(TestFactoryImpl::<
                    FormattedStringTest_SizeT_Test,
                >::internal_new_9b03c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_SizeT_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MaxSizeT_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_MaxSizeT_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_MaxSizeT_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_MaxSizeT_Test_VTABLE: rt::Const<
    (rt::VTable<FormattedStringTest_MaxSizeT_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FormattedStringTest_MaxSizeT_Test_vtable {
        destroy: FormattedStringTest_MaxSizeT_Test::dtor,
        delete: |p0| unsafe {
            FormattedStringTest_MaxSizeT_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FormattedStringTest_MaxSizeT_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FormattedStringTest_MaxSizeT_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_MaxSizeT_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = base_FormattedString_04b8e::op_shl::<usize>(&base_FormattedString_04b8e::new(), usize::MAX);
        let mut result_arr = FormattedString_usize::base_PrintToArray_const_5e898(&raw const message);
        // We used the full reserved array size.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                c"result_arr.size()".as_ptr(),
                &(FormattedString_usize::base_kMaxLen_1ac28 as usize),
                &__Cr_array_b7f31::<i8, 21>::__Cr_size_const_4e757(&raw const result_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let kMaxSizeTStr: *const i8 = c"18446744073709551615".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_5.p(), {
                    StrEq_const_i8_ptr(t_6.p(), kMaxSizeTStr);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_5.live(),
                    c"result_arr.data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 21>::data(&raw mut result_arr),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static FormattedStringTest_MaxSizeT_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_MaxSizeT_Test_test_info_() {
    *FormattedStringTest_MaxSizeT_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_419d_c419d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxSizeT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                71,
            ),
            __Cr_unique_ptr_419d_c419d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_MaxSizeT_Test>>(TestFactoryImpl::<
                    FormattedStringTest_MaxSizeT_Test,
                >::internal_new_bac9f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_MaxSizeT_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Combination_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Combination_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_Combination_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_Combination_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_Combination_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_Combination_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_Combination_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_Combination_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_Combination_Test_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTest_Combination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FormattedStringTest_Combination_Test_vtable {
        destroy: FormattedStringTest_Combination_Test::dtor,
        delete: |p0| unsafe {
            FormattedStringTest_Combination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FormattedStringTest_Combination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FormattedStringTest_Combination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_Combination_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message =
            FormattedString_i8_array_i32_i8_array_usize::base_op_shl_i8_array_ref_i8_array_ref_const_159_0bf37(
                &FormattedString_i8_array_i32_i8_array::op_shl_usize(
                    &FormattedString_i8_array_i32::base_op_shl_i8_array_ref_i8_array_ref_const_159_c05bc(
                        &base_FormattedString_i8_array_8be71::op_shl_i32(
                            &base_FormattedString_04b8e::op_shl_i8_array_ref::<10>(
                                &base_FormattedString_04b8e::new(),
                                c"Expected ".as_ptr() as *const [i8; 10],
                            ),
                            11,
                        ),
                        c" got ".as_ptr() as *const [i8; 6],
                    ),
                    42,
                ),
                c"!".as_ptr() as *const [i8; 2],
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i8_ptr_string_view(
                &raw mut gtest_ar,
                c"sizeof(size_t) == sizeof(uint32_t) ? \"%s%d%s%\" \"u\" \"%s\" : \"%s%d%s%\" \"l\" \"u\" \"%s\""
                    .as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                &if size_of::<usize>() == size_of::<u32>() { c"%s%d%s%u%s".as_ptr() } else { c"%s%d%s%lu%s".as_ptr() },
                FormattedString_i8_array_i32_84de_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let expected_array_len: usize =
            15usize.wrapping_add(kMaxPrintedIntLen as usize).wrapping_add(kMaxPrintedSizetLen as usize).wrapping_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_array_len".as_ptr(),
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                &raw const expected_array_len,
                &(FormattedString_i8_array_i32_84de::kMaxLen as usize),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_7.p(), {
                    StrEq::<20>(t_8.p(), c"Expected 11 got 42!".as_ptr() as *const [i8; 20]);
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 47>::data(
                        &mut FormattedString_i8_array_i32_84de::base_PrintToArray_const_63096(&raw const message),
                    ),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static FormattedStringTest_Combination_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_Combination_Test_test_info_() {
    *FormattedStringTest_Combination_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ccd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Combination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_5ccd::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FormattedStringTest_Combination_Test>>(TestFactoryImpl::<
                        FormattedStringTest_Combination_Test,
                    >::internal_new_1868d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FormattedStringTest_Combination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Uint32AndUint64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedStringTest_Uint32AndUint64_Test_vtable {
    pub destroy: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test),
    pub delete: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test),
    pub SetUp: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test),
    pub TearDown: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test),
    pub TestBody: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test),
    pub Setup: unsafe fn(*mut FormattedStringTest_Uint32AndUint64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FormattedStringTest_Uint32AndUint64_Test_VTABLE: rt::Const<(
    rt::VTable<FormattedStringTest_Uint32AndUint64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FormattedStringTest_Uint32AndUint64_Test_vtable {
        destroy: FormattedStringTest_Uint32AndUint64_Test::dtor,
        delete: |p0| unsafe {
            FormattedStringTest_Uint32AndUint64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FormattedStringTest_Uint32AndUint64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FormattedStringTest_Uint32AndUint64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FormattedStringTest_Uint32AndUint64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let message = FormattedString_u32_i8_array::op_shl_usize(
            &FormattedString_u32::op_shl_i8_array_ref(
                &base_FormattedString_04b8e::op_shl::<u32>(&base_FormattedString_04b8e::new(), 1),
                c" != ".as_ptr() as *const [i8; 5],
            ),
            2,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415::<8>(
                &raw mut gtest_ar,
                c"\"%\" \"u\" \"%s%\" \"l\" \"u\"".as_ptr(),
                c"decltype(message)::kFormat".as_ptr(),
                c"%u%s%lu".as_ptr() as *const [i8; 8],
                FormattedString_u32_i8_array_usize_kFormat.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let expected_array_len = (kMaxPrintedUint32Len + 4 + kMaxPrintedUint64Len + 1) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_array_len".as_ptr(),
                c"size_t{decltype(message)::kMaxLen}".as_ptr(),
                &raw const expected_array_len,
                &(FormattedString_u32_i8_array_usize::kMaxLen as usize),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, PolymorphicMatcher<StrEqualityMatcher_string>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher_string>>);
                MakePredicateFormatterFromMatcher_6138(t_7.p(), {
                    StrEq::<7>(t_8.p(), c"1 != 2".as_ptr() as *const [i8; 7]);
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher_string>>::call_i8_ptr(
                    &raw mut gtest_ar,
                    t_7.live(),
                    c"message.PrintToArray().data()".as_ptr(),
                    &__Cr_array_b7f31::<i8, 35>::data(
                        &mut FormattedString_u32_i8_array_usize::base_PrintToArray_const_8379b(&raw const message),
                    ),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static FormattedStringTest_Uint32AndUint64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FormattedStringTest_Uint32AndUint64_Test_test_info_() {
    *FormattedStringTest_Uint32AndUint64_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9ca2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FormattedStringTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Uint32AndUint64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                    95,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/string-format-unittest.cc".as_ptr(),
                    95,
                ),
                unique_ptr_9ca2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FormattedStringTest_Uint32AndUint64_Test>>(
                        TestFactoryImpl::<FormattedStringTest_Uint32AndUint64_Test>::internal_new_4560d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FormattedStringTest_Uint32AndUint64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
