// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/unique-array-unittest.cc

use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_0f74_b0f74, make_unique_T_712, unique_ptr_2bf1, unique_ptr_8d86};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::{__Cr_span_af3c9, span_const_i32_3};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_i32_i32, tuple_i32_i32_i32};
use crate::src::base::unique_array::{
    UniqueArray, UniqueCopyOf_usize, base_UniqueCopyOf_T_189_0cccf, base_UniqueCopyOf_T_189_66395,
};
use crate::test_::unittests::copies::lib::__algorithm::find_if::find_if_i32_ptr_Lambda;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArray_i32_3, ElementsAre_i32_i32, ElementsAre_i32_i32_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_UniqueArray_i32_UniqueArray_i32;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAreArrayMatcher, ElementsAreMatcher, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32,
    internal_MakePredicateFormatterFromMatcher_T_1737_827cb, internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_Equals_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_Equals_Test_vtable {
    pub destroy: unsafe fn(*mut UniqueArrayTest_Equals_Test),
    pub delete: unsafe fn(*mut UniqueArrayTest_Equals_Test),
    pub SetUp: unsafe fn(*mut UniqueArrayTest_Equals_Test),
    pub TearDown: unsafe fn(*mut UniqueArrayTest_Equals_Test),
    pub TestBody: unsafe fn(*mut UniqueArrayTest_Equals_Test),
    pub Setup: unsafe fn(*mut UniqueArrayTest_Equals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UniqueArrayTest_Equals_Test_VTABLE: rt::Const<(rt::VTable<UniqueArrayTest_Equals_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UniqueArrayTest_Equals_Test_vtable {
            destroy: UniqueArrayTest_Equals_Test::dtor,
            delete: |p0| unsafe {
                UniqueArrayTest_Equals_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UniqueArrayTest_Equals_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UniqueArrayTest_Equals_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut int_arr = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_New_usize_ecb4d(&raw mut int_arr, 4);
        let _int_arr = rt::guard(&raw mut int_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"int_arr.size()".as_ptr(),
                &4,
                &UniqueArray::<i32, *mut i32>::size(&raw const int_arr),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let find_non_zero = UniqueArrayTest_Equals_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<i32>(
                &raw mut gtest_ar,
                c"int_arr.end()".as_ptr(),
                c"std::find_if(int_arr.begin(), int_arr.end(), find_non_zero)".as_ptr(),
                &UniqueArray::<i32, *mut i32>::base_end_const_b725b(&raw const int_arr),
                &find_if_i32_ptr_Lambda(
                    UniqueArray::<i32, *mut i32>::begin(&raw const int_arr),
                    UniqueArray::<i32, *mut i32>::base_end_const_b725b(&raw const int_arr),
                    find_non_zero,
                ),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut init_arr1 = rt::room!(UniqueArray<i32, *mut i32>);
        base_UniqueCopyOf_T_189_0cccf::<i32, 3>(&raw mut init_arr1, UniqueArrayTest_Equals_Test_TestBody_kInit.p());
        let _init_arr1 = rt::guard(&raw mut init_arr1);
        // Note: `const int` should also work: We initialize the unique array, but
        // afterwards it's non-modifiable.
        let mut init_arr2 = rt::room!(UniqueArray<i32, *mut i32>);
        base_UniqueCopyOf_T_189_66395::<i32>(
            &raw mut init_arr2,
            __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_452_73aef::<3>(
                UniqueArrayTest_Equals_Test_TestBody_kInit.p(),
            ),
        );
        let _init_arr2 = rt::guard(&raw mut init_arr2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const init_arr1,
                &span_const_i32_3::__Cr_new_T_240b5(UniqueArrayTest_Equals_Test_TestBody_kInit.p()),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_span_const_i32_3_UniqueArray_i32(
                &raw mut gtest_ar,
                c"std::span(kInit)".as_ptr(),
                c"init_arr1".as_ptr(),
                &span_const_i32_3::__Cr_new_T_240b5(UniqueArrayTest_Equals_Test_TestBody_kInit.p()),
                &raw const init_arr1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_UniqueArray_i32(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"init_arr2".as_ptr(),
                &raw const init_arr1,
                &raw const init_arr2,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_UniqueArray_i32(
                &raw mut gtest_ar,
                c"init_arr2".as_ptr(),
                c"init_arr1".as_ptr(),
                &raw const init_arr2,
                &raw const init_arr1,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_UniqueArray_i32_UniqueArray_i32(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"int_arr".as_ptr(),
                &raw const init_arr1,
                &raw const int_arr,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UniqueArrayTest_Equals_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UniqueArrayTest_Equals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UniqueArrayTest_Equals_Test_test_info_() {
    *UniqueArrayTest_Equals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0f74_b0f74);
        string::ctor_0(t_1.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Equals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    15,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                15,
            ),
            __Cr_unique_ptr_0f74_b0f74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UniqueArrayTest_Equals_Test>>(TestFactoryImpl::<
                    UniqueArrayTest_Equals_Test,
                >::internal_new_7ca39(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UniqueArrayTest_Equals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_Equals_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl UniqueArrayTest_Equals_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> bool { i != 0 }
}

pub static UniqueArrayTest_Equals_Test_TestBody_kInit: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_FactoriesAndViews_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_FactoriesAndViews_Test_vtable {
    pub destroy: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test),
    pub delete: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test),
    pub SetUp: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test),
    pub TearDown: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test),
    pub TestBody: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test),
    pub Setup: unsafe fn(*mut UniqueArrayTest_FactoriesAndViews_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UniqueArrayTest_FactoriesAndViews_Test_VTABLE: rt::Const<(
    rt::VTable<UniqueArrayTest_FactoriesAndViews_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniqueArrayTest_FactoriesAndViews_Test_vtable {
        destroy: UniqueArrayTest_FactoriesAndViews_Test::dtor,
        delete: |p0| unsafe {
            UniqueArrayTest_FactoriesAndViews_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UniqueArrayTest_FactoriesAndViews_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UniqueArrayTest_FactoriesAndViews_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut fill_arr = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::New_T(&raw mut fill_arr, 3, 42);
        let _fill_arr = rt::guard(&raw mut fill_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"fill_arr.size()".as_ptr(),
                &3,
                &UniqueArray::<i32, *mut i32>::size(&raw const fill_arr),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32_i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_2cf6d(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32_i32>>(ElementsAre_i32_i32_i32(42, 42, 42)), c"fill_arr.as_span()".as_ptr(), &UniqueArray::<i32, *mut i32>::base_as_span_const_05b4d(&raw const fill_arr));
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut const_fill_arr = rt::room!(UniqueArray<i32, *const i32>);
        UniqueArray::<i32, *const i32>::New_i32(&raw mut const_fill_arr, 2, 7);
        let _const_fill_arr = rt::guard(&raw mut const_fill_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"const_fill_arr.size()".as_ptr(),
                &2,
                &UniqueArray::<i32, *const i32>::size(&raw const const_fill_arr),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32>>::internal_call_span_const_i32_i8_ptr_span_const_i32_ref_const_1693_fe7d9(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32>>(ElementsAre_i32_i32(7, 7)), c"const_fill_arr.as_span()".as_ptr(), &UniqueArray::<i32, *const i32>::base_as_span_const_38485(&raw const const_fill_arr));
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let mut copied_ptr = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::CopiedFrom_usize(
            &raw mut copied_ptr,
            UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p() as *const i32,
            3,
        );
        let _copied_ptr = rt::guard(&raw mut copied_ptr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_14, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_13, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d::<i32>(t_13.p(), {
                    ElementsAreArray_i32_3(t_14.p(), UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p());
                    t_14.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_afbe1(&raw mut gtest_ar, t_13.live(), c"copied_ptr.as_span()".as_ptr(), &UniqueArray::<i32, *mut i32>::base_as_span_const_05b4d(&raw const copied_ptr));
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"copied_ptr".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const copied_ptr,
                &span_const_i32_3::__Cr_new_T_240b5(UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p()),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        let mut copied_span = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::CopiedFrom(
            &raw mut copied_span,
            __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_468_d3d23(span_const_i32_3::__Cr_new_T_240b5(
                UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p(),
            )),
        );
        let _copied_span = rt::guard(&raw mut copied_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_21, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d::<i32>(t_21.p(), {
                    ElementsAreArray_i32_3(t_22.p(), UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p());
                    t_22.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_afbe1(&raw mut gtest_ar, t_21.live(), c"copied_span.as_span()".as_ptr(), &UniqueArray::<i32, *mut i32>::base_as_span_const_05b4d(&raw const copied_span));
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"copied_span".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const copied_span,
                &span_const_i32_3::__Cr_new_T_240b5(UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p()),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let mut const_copied_span = rt::room!(UniqueArray<i32, *const i32>);
        UniqueArray::<i32, *const i32>::CopiedFrom_span_const_i32(
            &raw mut const_copied_span,
            __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_468_d3d23(span_const_i32_3::__Cr_new_T_240b5(
                UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p(),
            )),
        );
        let _const_copied_span = rt::guard(&raw mut const_copied_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_30, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_29, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d::<i32>(t_29.p(), {
                    ElementsAreArray_i32_3(t_30.p(), UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p());
                    t_30.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::internal_call_span_const_i32_i8_ptr_span_const_i32_ref_const_1693_784bb(&raw mut gtest_ar, t_29.live(), c"const_copied_span.as_span()".as_ptr(), &UniqueArray::<i32, *const i32>::base_as_span_const_38485(&raw const const_copied_span));
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_92ad(
                &raw mut gtest_ar,
                c"const_copied_span".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const const_copied_span,
                &span_const_i32_3::__Cr_new_T_240b5(UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p()),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let mut copy_of_ptr = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueCopyOf_usize::<i32>(
            &raw mut copy_of_ptr,
            UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit.p() as *const i32,
            2,
        );
        let _copy_of_ptr = rt::guard(&raw mut copy_of_ptr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_6c58b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32>>(ElementsAre_i32_i32(4, 11)), c"copy_of_ptr.as_span()".as_ptr(), &UniqueArray::<i32, *mut i32>::base_as_span_const_05b4d(&raw const copy_of_ptr));
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_6c58b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32>>(ElementsAre_i32_i32(4, 11)), c"copied_span.first(2)".as_ptr(), &UniqueArray::<i32, *mut i32>::first(&raw const copied_span, 2));
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_6c58b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32>>(ElementsAre_i32_i32(11, 3)), c"copied_span.last(2)".as_ptr(), &UniqueArray::<i32, *mut i32>::last(&raw const copied_span, 2));
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_i32_i32>>::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_6c58b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_i32_i32>>(ElementsAre_i32_i32(11, 3)), c"copied_span.subspan(1)".as_ptr(), &UniqueArray::<i32, *mut i32>::base_subspan_usize_usize_const_a4915(&raw const copied_span, 1, dynamic_extent));
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32::internal_call_span_i32_i8_ptr_span_i32_ref_const_1693_8e886(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>(ElementsAre::<i32>(11)), c"copied_span.subspan(1, 1)".as_ptr(), &UniqueArray::<i32, *mut i32>::base_subspan_usize_usize_const_a4915(&raw const copied_span, 1, 1));
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UniqueArrayTest_FactoriesAndViews_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UniqueArrayTest_FactoriesAndViews_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UniqueArrayTest_FactoriesAndViews_Test_test_info_() {
    *UniqueArrayTest_FactoriesAndViews_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8d86);
            string::ctor_0(t_1.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FactoriesAndViews".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        34,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                    34,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                    34,
                ),
                unique_ptr_8d86::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UniqueArrayTest_FactoriesAndViews_Test>>(
                        TestFactoryImpl::<UniqueArrayTest_FactoriesAndViews_Test>::internal_new_84e4d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UniqueArrayTest_FactoriesAndViews_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UniqueArrayTest_FactoriesAndViews_Test_TestBody_kInit: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_MoveConstructionAndAssignment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTest_MoveConstructionAndAssignment_Test_vtable {
    pub destroy: unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test),
    pub delete: unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test),
    pub SetUp: unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test),
    pub TearDown: unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test),
    pub TestBody: unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test),
    pub Setup:
        unsafe fn(*mut UniqueArrayTest_MoveConstructionAndAssignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UniqueArrayTest_MoveConstructionAndAssignment_Test_VTABLE: rt::Const<(
    rt::VTable<UniqueArrayTest_MoveConstructionAndAssignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UniqueArrayTest_MoveConstructionAndAssignment_Test_vtable {
        destroy: UniqueArrayTest_MoveConstructionAndAssignment_Test::dtor,
        delete: |p0| unsafe {
            UniqueArrayTest_MoveConstructionAndAssignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UniqueArrayTest_MoveConstructionAndAssignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UniqueArrayTest_MoveConstructionAndAssignment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut int_arr = rt::room!(UniqueArray<i32, *mut i32>);
        base_UniqueCopyOf_T_189_0cccf::<i32, 3>(
            &raw mut int_arr,
            UniqueArrayTest_MoveConstructionAndAssignment_Test_TestBody_kValues.p(),
        );
        let _int_arr = rt::guard(&raw mut int_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"int_arr.size()".as_ptr(),
                &3,
                &UniqueArray::<i32, *mut i32>::size(&raw const int_arr),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::local!(move_constructed_arr, UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_ctor_T_79_06f03(move_constructed_arr, &raw mut int_arr);
        let _move_constructed_arr = rt::guard(move_constructed_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"move_constructed_arr".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                move_constructed_arr,
                &span_const_i32_3::__Cr_new_T_240b5(
                    UniqueArrayTest_MoveConstructionAndAssignment_Test_TestBody_kValues.p(),
                ),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut move_assigned_to_empty = UniqueArray::<i32, *mut i32>::base_new_491a7();
        let _move_assigned_to_empty = rt::guard(&raw mut move_assigned_to_empty);
        UniqueArray::<i32, *mut i32>::base_op_assign_T_85_a9415(&raw mut move_assigned_to_empty, move_constructed_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"move_assigned_to_empty".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                &raw const move_assigned_to_empty,
                &span_const_i32_3::__Cr_new_T_240b5(
                    UniqueArrayTest_MoveConstructionAndAssignment_Test_TestBody_kValues.p(),
                ),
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
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let mut move_assigned_to_non_empty = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_New_usize_ecb4d(&raw mut move_assigned_to_non_empty, 2);
        let _move_assigned_to_non_empty = rt::guard(&raw mut move_assigned_to_non_empty);
        UniqueArray::<i32, *mut i32>::base_op_assign_T_85_a9415(
            &raw mut move_assigned_to_non_empty,
            &raw mut move_assigned_to_empty,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_UniqueArray_i32_span_const_i32_3(
                &raw mut gtest_ar,
                c"move_assigned_to_non_empty".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                &raw const move_assigned_to_non_empty,
                &span_const_i32_3::__Cr_new_T_240b5(
                    UniqueArrayTest_MoveConstructionAndAssignment_Test_TestBody_kValues.p(),
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // All but the last array must be empty (length 0, nullptr data).
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UniqueArray::<i32, *mut i32>::empty(&raw const int_arr)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"int_arr.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    UniqueArray::<i32, *mut i32>::begin(&raw const int_arr).is_null(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"int_arr.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UniqueArray::<i32, *mut i32>::empty(
                    move_constructed_arr,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed_arr.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    UniqueArray::<i32, *mut i32>::begin(move_constructed_arr).is_null(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed_arr.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UniqueArray::<i32, *mut i32>::empty(
                    &raw const move_assigned_to_empty,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_assigned_to_empty.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    UniqueArray::<i32, *mut i32>::begin(&raw const move_assigned_to_empty).is_null(),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_assigned_to_empty.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const UniqueArrayTest_MoveConstructionAndAssignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UniqueArrayTest_MoveConstructionAndAssignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UniqueArrayTest_MoveConstructionAndAssignment_Test_test_info_() {
    *UniqueArrayTest_MoveConstructionAndAssignment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bf1);
        string::ctor_0(t_1.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveConstructionAndAssignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_2bf1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UniqueArrayTest_MoveConstructionAndAssignment_Test>>(
                    TestFactoryImpl::<UniqueArrayTest_MoveConstructionAndAssignment_Test>::internal_new_5e735(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UniqueArrayTest_MoveConstructionAndAssignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UniqueArrayTest_MoveConstructionAndAssignment_Test_TestBody_kValues: rt::Const<[i32; 3]> =
    rt::Const::new([4, 11, 3]);
