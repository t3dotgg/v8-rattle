// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From test/unittests/base/smallmap-unittest.cc

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2ccc_12ccc, make_unique_T_712, unique_ptr_064b, unique_ptr_0fc8, unique_ptr_5e8a, unique_ptr_5f62,
    unique_ptr_7b96, unique_ptr_8ed1, unique_ptr_bc07, unique_ptr_bdf4, unique_ptr_c34e, unique_ptr_c53b,
    unique_ptr_d2b1, unique_ptr_dd73, unique_ptr_ed43,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, __Cr_make_pair_T_T_525_a8df9, pair};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::unordered_map_i32_i32;
use crate::src::base::small_map::{
    SmallMap_1524, SmallMap_16a0, SmallMap_16a0_iterator, SmallMap_2dbe, SmallMap_38ac, SmallMap_3b85,
    SmallMap_3b85_iterator, SmallMap_a279_const_iterator, SmallMap_a279_iterator,
    SmallMap_map_i32_i32_4_equal_to_i32_iterator, base_SmallMap_9134b, base_SmallMap_d1e8f,
};
use crate::test_::unittests::copies::opaque::select_equal_key_map_i32_i32_0_equal_key;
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

// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_General_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_General_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_General_Test),
    pub delete: unsafe fn(*mut SmallMapTest_General_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_General_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_General_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_General_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_General_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_General_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_General_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_General_Test_vtable {
            destroy: SmallMapTest_General_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_General_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_General_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_General_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_General_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _m = rt::guard(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(&raw const m),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &0) = 5;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(&raw const m),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"1u".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const m),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &9) = 2;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(&raw const m),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const m),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &9),
                &2,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &0),
                &5,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const m),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let mut iter = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_begin_1758b(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &5,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        SmallMap_a279_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(*iter).first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*iter.base_op_deref_const_4a4ff()).first,
                &9,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(*iter).second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*iter.base_op_deref_const_4a4ff()).second,
                &2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        SmallMap_a279_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &8) = 23;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &1234) = 90;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &-5) = 6;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &9),
                &2,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &0),
                &5,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[1234]".as_ptr(),
                c"90".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &1234),
                &90,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[8]".as_ptr(),
                c"23".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &8),
                &23,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[-5]".as_ptr(),
                c"6".as_ptr(),
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &-5),
                &6,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"5u".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const m),
                &5,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(&raw const m),
                ),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const m),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_78, basic_string<i8>);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_78.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_78.live()
                        }),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        iter = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_begin_1758b(&raw mut m);
        for _ in 0..5i32 {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        !SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                            &raw const iter,
                            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_82, basic_string<i8>);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            63,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_82.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter != m.end()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_82.live()
                            }),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
            SmallMap_a279_iterator::base_op_inc_05b81(&raw mut iter);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_86, basic_string<i8>);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_86.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_86.live()
                        }),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        let ref_ = &raw const m;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_a279_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
                        &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_find_i32_ref_const_ffb8c(ref_, &1234),
                        &SmallMap_a279_const_iterator::new_iterator_ref(
                            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_90, basic_string<i8>);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_90.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref.find(1234) != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_90.live()
                        }),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_a279_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
                        &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_find_i32_ref_const_ffb8c(ref_, &5678),
                        &SmallMap_a279_const_iterator::new_iterator_ref(
                            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut m),
                        ),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_94, basic_string<i8>);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_94.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref.find(5678) == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_94.live()
                        }),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
    }
}

pub static SmallMapTest_General_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_General_Test_test_info_() {
    *SmallMapTest_General_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"General".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_dd73::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_General_Test>>(TestFactoryImpl::<
                    SmallMapTest_General_Test,
                >::internal_new_5cce9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_General_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_PostFixIteratorIncrement_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_PostFixIteratorIncrement_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test),
    pub delete: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_PostFixIteratorIncrement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_PostFixIteratorIncrement_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_PostFixIteratorIncrement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_PostFixIteratorIncrement_Test_vtable {
        destroy: SmallMapTest_PostFixIteratorIncrement_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_PostFixIteratorIncrement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_PostFixIteratorIncrement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_PostFixIteratorIncrement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_PostFixIteratorIncrement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _m = rt::guard(&raw mut m);
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &0) = 5;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut m, &2) = 3;
        let mut iter = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_begin_1758b(&raw mut m);
        let mut last = SmallMap_a279_iterator::op_post_inc(&raw mut iter, 0);
        SmallMap_a279_iterator::base_op_inc_05b81(&raw mut last);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(&raw const last, iter),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last == iter".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut iter = SmallMap_a279_const_iterator::new_iterator_ref(
            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_begin_1758b(&raw mut m),
        );
        let mut last = SmallMap_a279_const_iterator::op_post_inc(&raw mut iter, 0);
        SmallMap_a279_const_iterator::base_op_inc_ddfcd(&raw mut last);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_a279_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
                        &raw const last,
                        &raw const iter,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last == iter".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static SmallMapTest_PostFixIteratorIncrement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_PostFixIteratorIncrement_Test_test_info_() {
    *SmallMapTest_PostFixIteratorIncrement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d2b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostFixIteratorIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_d2b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_PostFixIteratorIncrement_Test>>(
                    TestFactoryImpl::<SmallMapTest_PostFixIteratorIncrement_Test>::internal_new_4ab53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_PostFixIteratorIncrement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Based on the General testcase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_CopyConstructor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_CopyConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_CopyConstructor_Test),
    pub delete: unsafe fn(*mut SmallMapTest_CopyConstructor_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_CopyConstructor_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_CopyConstructor_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_CopyConstructor_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_CopyConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_CopyConstructor_Test_VTABLE: rt::Const<
    (rt::VTable<SmallMapTest_CopyConstructor_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_CopyConstructor_Test_vtable {
        destroy: SmallMapTest_CopyConstructor_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_CopyConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_CopyConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_CopyConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_CopyConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
        // Based on the General testcase.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut src = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _src = rt::guard(&raw mut src);
        {
            rt::local!(m, base_SmallMap_d1e8f<unordered_map_i32_i32>);
            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::ctor(m, &raw const src);
            let _m = rt::guard(m);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(m),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            99,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src, &0) = 5;
        {
            rt::local!(m, base_SmallMap_d1e8f<unordered_map_i32_i32>);
            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::ctor(m, &raw const src);
            let _m_2 = rt::guard(m);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(m),
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            106,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"1u".as_ptr(),
                    &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(m),
                    &1,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            107,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src, &9) = 2;
        {
            rt::local!(m, base_SmallMap_d1e8f<unordered_map_i32_i32>);
            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::ctor(m, &raw const src);
            let _m_3 = rt::guard(m);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(m),
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"2u".as_ptr(),
                    &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(m),
                    &2,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[9]".as_ptr(),
                    c"2".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &9),
                    &2,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[0]".as_ptr(),
                    c"5".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &0),
                    &5,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(m),
                    ),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_28, basic_string<i8>);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.UsingFullMap()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_28.live()
                            }),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src, &8) = 23;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src, &1234) = 90;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src, &-5) = 6;
        {
            rt::local!(m, base_SmallMap_d1e8f<unordered_map_i32_i32>);
            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::ctor(m, &raw const src);
            let _m_4 = rt::guard(m);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[9]".as_ptr(),
                    c"2".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &9),
                    &2,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            128,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[0]".as_ptr(),
                    c"5".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &0),
                    &5,
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            129,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[1234]".as_ptr(),
                    c"90".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &1234),
                    &90,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[8]".as_ptr(),
                    c"23".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &8),
                    &23,
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[-5]".as_ptr(),
                    c"6".as_ptr(),
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(m, &-5),
                    &6,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"5u".as_ptr(),
                    &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(m),
                    &5,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            133,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(m),
                    ),
                    expected_result: false,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_47, Message);
                        rt::temp!(t_50, basic_string<i8>);
                        rt::temp!(t_49, AssertHelper);
                        Message::ctor(t_47.p());
                        let a_48 = t_47.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_49.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            134,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_50.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_50.live()
                            }),
                        );
                        AssertHelper::op_assign(t_49.live(), a_48);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(m),
                    ),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_51, Message);
                        rt::temp!(t_54, basic_string<i8>);
                        rt::temp!(t_53, AssertHelper);
                        Message::ctor(t_51.p());
                        let a_52 = t_51.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_53.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            135,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_54.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.UsingFullMap()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_54.live()
                            }),
                        );
                        AssertHelper::op_assign(t_53.live(), a_52);
                    }
                }
            }
        }
    }
}

pub static SmallMapTest_CopyConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_CopyConstructor_Test_test_info_() {
    *SmallMapTest_CopyConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_064b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_064b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_CopyConstructor_Test>>(TestFactoryImpl::<
                    SmallMapTest_CopyConstructor_Test,
                >::internal_new_6a0e6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_CopyConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn SmallMapIsSubset_unordered_map_i32_i32(
    a: *const base_SmallMap_d1e8f<unordered_map_i32_i32>,
    b: *const base_SmallMap_d1e8f<unordered_map_i32_i32>,
) -> bool {
    let mut it = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::begin_const(a);
    while !SmallMap_a279_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
        &raw const it,
        &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_const_5658f(a),
    ) {
        let it_in_b = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_find_i32_ref_const_ffb8c(
            b,
            &raw const (*it.base_op_arrow_const_e88df()).first,
        );
        if SmallMap_a279_const_iterator::base_op_eq_const_iterator_ref_const_e43b9(
            &raw const it_in_b,
            &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_const_5658f(b),
        ) || (*it_in_b.base_op_arrow_const_e88df()).second != (*it.base_op_arrow_const_e88df()).second
        {
            return false;
        }
        SmallMap_a279_const_iterator::base_op_inc_ddfcd(&raw mut it);
    }
    true
}

pub unsafe fn SmallMapEqual_unordered_map_i32_i32(
    a: *const base_SmallMap_d1e8f<unordered_map_i32_i32>,
    b: *const base_SmallMap_d1e8f<unordered_map_i32_i32>,
) -> bool {
    SmallMapIsSubset_unordered_map_i32_i32(a, b) && SmallMapIsSubset_unordered_map_i32_i32(b, a)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_AssignmentOperator_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_AssignmentOperator_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test),
    pub delete: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_AssignmentOperator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_AssignmentOperator_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_AssignmentOperator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_AssignmentOperator_Test_vtable {
        destroy: SmallMapTest_AssignmentOperator_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_AssignmentOperator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_AssignmentOperator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_AssignmentOperator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_AssignmentOperator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut src_small = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _src_small = rt::guard(&raw mut src_small);
        let mut src_large = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _src_large = rt::guard(&raw mut src_large);
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_small, &1) = 20;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_small, &2) = 21;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_small, &3) = 22;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_small),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_small.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &1) = 20;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &2) = 21;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &3) = 22;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &5) = 23;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &6) = 24;
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut src_large, &7) = 25;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_large),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_large.UsingFullMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Assignments to empty.
        let mut dest_small = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _dest_small = rt::guard(&raw mut dest_small);
        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::op_assign(&raw mut dest_small, &raw const src_small);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMapEqual_unordered_map_i32_i32(
                    &raw const dest_small,
                    &raw const src_small,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_small, src_small)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"dest_small.UsingFullMap()".as_ptr(),
                c"src_small.UsingFullMap()".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const dest_small),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_small),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut dest_large = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _dest_large = rt::guard(&raw mut dest_large);
        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::op_assign(&raw mut dest_large, &raw const src_large);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMapEqual_unordered_map_i32_i32(
                    &raw const dest_large,
                    &raw const src_large,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_large)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"dest_large.UsingFullMap()".as_ptr(),
                c"src_large.UsingFullMap()".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const dest_large),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_large),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        // Assignments which assign from full to small, and vice versa.
        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::op_assign(&raw mut dest_small, &raw const src_large);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMapEqual_unordered_map_i32_i32(
                    &raw const dest_small,
                    &raw const src_large,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_small, src_large)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"dest_small.UsingFullMap()".as_ptr(),
                c"src_large.UsingFullMap()".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const dest_small),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_large),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::op_assign(&raw mut dest_large, &raw const src_small);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMapEqual_unordered_map_i32_i32(
                    &raw const dest_large,
                    &raw const src_small,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_small)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"dest_large.UsingFullMap()".as_ptr(),
                c"src_small.UsingFullMap()".as_ptr(),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const dest_large),
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::UsingFullMap(&raw const src_small),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        // Double check that SmallMapEqual works:
        *<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_op_index_i32_ref_7aedb(&raw mut dest_large, &42) = 666;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMapEqual_unordered_map_i32_i32(
                    &raw const dest_large,
                    &raw const src_small,
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_small)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static SmallMapTest_AssignmentOperator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_AssignmentOperator_Test_test_info_() {
    *SmallMapTest_AssignmentOperator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssignmentOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_5e8a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SmallMapTest_AssignmentOperator_Test>>(TestFactoryImpl::<
                        SmallMapTest_AssignmentOperator_Test,
                    >::internal_new_7ef02(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_AssignmentOperator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Insert_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Insert_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_Insert_Test),
    pub delete: unsafe fn(*mut SmallMapTest_Insert_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_Insert_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_Insert_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_Insert_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_Insert_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_Insert_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_Insert_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_Insert_Test_vtable {
            destroy: SmallMapTest_Insert_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_Insert_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_Insert_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_Insert_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_Insert_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sm = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _sm = rt::guard(&raw mut sm);
        // loop through the transition from small map to map.
        let mut i: i32 = 1;
        while i <= 10 {
            // insert an element
            let mut ret_ = pair::<SmallMap_a279_iterator, bool>::new_1608();
            pair::<SmallMap_a279_iterator, bool>::__Cr_op_assign_T_a1b69(
                &raw mut ret_,
                &mut <base_SmallMap_d1e8f<unordered_map_i32_i32>>::insert(
                    &raw mut sm,
                    &pair::<i32, i32>::__Cr_new_T_185_7fbb1(__Cr_make_pair_T_T_525_9be21::<i32, i32>(
                        i,
                        100i32.wrapping_mul(i),
                    )),
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ret_.second),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                            &raw const ret_.first,
                            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const i),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            206,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*ret_.first.base_op_arrow_const_81631()).first,
                    &raw const i,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"ret.first->second".as_ptr(),
                    c"100 * i".as_ptr(),
                    &raw const (*ret_.first.base_op_arrow_const_81631()).second,
                    &100i32.wrapping_mul(i),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            // try to insert it again with different value, fails, but we still get an
            // iterator back with the original value.
            pair::<SmallMap_a279_iterator, bool>::__Cr_op_assign_T_a1b69(
                &raw mut ret_,
                &mut <base_SmallMap_d1e8f<unordered_map_i32_i32>>::insert(
                    &raw mut sm,
                    &pair::<i32, i32>::__Cr_new_T_185_7fbb1(__Cr_make_pair_T_T_525_9be21::<i32, i32>(
                        i,
                        i.wrapping_neg(),
                    )),
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ret_.second),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            213,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                            &raw const ret_.first,
                            <base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const i),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            214,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*ret_.first.base_op_arrow_const_81631()).first,
                    &raw const i,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"ret.first->second".as_ptr(),
                    c"100 * i".as_ptr(),
                    &raw const (*ret_.first.base_op_arrow_const_81631()).second,
                    &100i32.wrapping_mul(i),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_26, Message);
                        rt::temp!(t_28, AssertHelper);
                        Message::ctor(t_26.p());
                        let a_27 = t_26.live() as *const Message;
                        AssertHelper::ctor(
                            t_28.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            216,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
            // check the state of the map.
            let mut j: i32 = 1;
            while j <= i {
                let it = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const j);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            !SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                                &raw const it,
                                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut sm),
                            ),
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_29, Message);
                            rt::temp!(t_32, basic_string<i8>);
                            rt::temp!(t_31, AssertHelper);
                            Message::ctor(t_29.p());
                            let a_30 = t_29.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_31.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    __size_: 46,
                                    _of: std::marker::PhantomData,
                                },
                                221,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_32.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"it != sm.end()".as_ptr(),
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
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"it->first".as_ptr(),
                        c"j".as_ptr(),
                        &raw const (*it.base_op_arrow_const_81631()).first,
                        &raw const j,
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_33, Message);
                            rt::temp!(t_35, AssertHelper);
                            Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const Message;
                            AssertHelper::ctor(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                222,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"it->second".as_ptr(),
                        c"j * 100".as_ptr(),
                        &raw const (*it.base_op_arrow_const_81631()).second,
                        &j.wrapping_mul(100),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                223,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_38.live(), a_37);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"sm.size()".as_ptr(),
                    c"static_cast<size_t>(i)".as_ptr(),
                    &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const sm),
                    &(i as usize),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            225,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_empty_const_7c05a(&raw const sm),
                    ),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_45, basic_string<i8>);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            226,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_45.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sm.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_45.live()
                            }),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SmallMapTest_Insert_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_Insert_Test_test_info_() {
    *SmallMapTest_Insert_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b96);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Insert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                197,
            ),
            unique_ptr_7b96::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_Insert_Test>>(TestFactoryImpl::<
                    SmallMapTest_Insert_Test,
                >::internal_new_69082(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_Insert_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_InsertRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_InsertRange_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_InsertRange_Test),
    pub delete: unsafe fn(*mut SmallMapTest_InsertRange_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_InsertRange_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_InsertRange_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_InsertRange_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_InsertRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_InsertRange_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_InsertRange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_InsertRange_Test_vtable {
            destroy: SmallMapTest_InsertRange_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_InsertRange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_InsertRange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_InsertRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_InsertRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // loop through the transition from small map to map.
        let mut elements: i32 = 0;
        while elements <= 10 {
            {
                let mut normal_map = unordered_map_i32_i32::new();
                let _normal_map = rt::guard(&raw mut normal_map);
                let mut i: i32 = 1;
                while i <= elements {
                    unordered_map_i32_i32::insert_pair_i32_i32_0(
                        &raw mut normal_map,
                        &mut __Cr_make_pair_T_T_525_9be21::<i32, i32>(i, 100i32.wrapping_mul(i)),
                    );
                    i = i.wrapping_add(1);
                }
                let mut sm = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
                let _sm = rt::guard(&raw mut sm);
                <base_SmallMap_d1e8f<unordered_map_i32_i32>>::insert_1b7b(
                    &raw mut sm,
                    unordered_map_i32_i32::begin(&raw mut normal_map),
                    unordered_map_i32_i32::end(&raw mut normal_map),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"normal_map.size()".as_ptr(),
                        c"sm.size()".as_ptr(),
                        &unordered_map_i32_i32::size(&raw const normal_map),
                        &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const sm),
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                240,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                let mut i: i32 = 1;
                while i <= elements {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                !SmallMap_a279_iterator::base_op_eq_iterator_ref_const_0f9bf(
                                    &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const i),
                                    <base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_end_94faf(&raw mut sm),
                                ),
                            ),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_5, Message);
                                rt::temp!(t_8, basic_string<i8>);
                                rt::temp!(t_7, AssertHelper);
                                Message::ctor(t_5.p());
                                let a_6 = t_5.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_7.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                        __size_: 46,
                                        _of: std::marker::PhantomData,
                                    },
                                    242,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_8.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"sm.find(i) != sm.end()".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_8.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_7.live(), a_6);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"sm.find(i)->first".as_ptr(),
                            c"i".as_ptr(),
                            &raw const (*<base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const i)
                                .base_op_arrow_const_81631())
                            .first,
                            &raw const i,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_9, Message);
                                rt::temp!(t_11, AssertHelper);
                                Message::ctor(t_9.p());
                                let a_10 = t_9.live() as *const Message;
                                AssertHelper::ctor(
                                    t_11.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    243,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_11.live(), a_10);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"sm.find(i)->second".as_ptr(),
                            c"100 * i".as_ptr(),
                            &raw const (*<base_SmallMap_d1e8f<unordered_map_i32_i32>>::find(&raw mut sm, &raw const i)
                                .base_op_arrow_const_81631())
                            .second,
                            &100i32.wrapping_mul(i),
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_12, Message);
                                rt::temp!(t_14, AssertHelper);
                                Message::ctor(t_12.p());
                                let a_13 = t_12.live() as *const Message;
                                AssertHelper::ctor(
                                    t_14.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    244,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_14.live(), a_13);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            elements = elements.wrapping_add(1);
        }
    }
}

pub static SmallMapTest_InsertRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_InsertRange_Test_test_info_() {
    *SmallMapTest_InsertRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ed1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_8ed1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_InsertRange_Test>>(TestFactoryImpl::<
                    SmallMapTest_InsertRange_Test,
                >::internal_new_4751b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_InsertRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Erase_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Erase_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_Erase_Test),
    pub delete: unsafe fn(*mut SmallMapTest_Erase_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_Erase_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_Erase_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_Erase_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_Erase_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_Erase_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_Erase_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_Erase_Test_vtable {
            destroy: SmallMapTest_Erase_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_Erase_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_Erase_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_Erase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_Erase_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, SmallMap_16a0);
        SmallMap_16a0::ctor(m);
        let _m = rt::guard(m);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_1.live()) = 1;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_2.live()) = 2;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_3.live()) = 3;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_4, basic_string<i8>);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[\"monday\"]".as_ptr(),
                    c"1".as_ptr(),
                    SmallMap_16a0::op_index_string_ref(m, {
                        <basic_string<i8>>::ctor_0(t_4.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_8, basic_string<i8>);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[\"tuesday\"]".as_ptr(),
                    c"2".as_ptr(),
                    SmallMap_16a0::op_index_string_ref(m, {
                        <basic_string<i8>>::ctor_0(t_8.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_8.live()
                    }),
                    &2,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_12, basic_string<i8>);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[\"wednesday\"]".as_ptr(),
                    c"3".as_ptr(),
                    SmallMap_16a0::op_index_string_ref(m, {
                        <basic_string<i8>>::ctor_0(t_12.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_12.live()
                    }),
                    &3,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"tuesday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_16.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_16.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::UsingFullMap(m)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        let mut iter = SmallMap_16a0::base_begin_ab192(m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        264,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<7>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"monday\"".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                c"monday".as_ptr() as *const [i8; 7],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"1".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &1,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<8>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"tuesday\"".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                c"tuesday".as_ptr() as *const [i8; 8],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<10>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"wednesday\"".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                c"wednesday".as_ptr() as *const [i8; 10],
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"3".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &3,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_58, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.erase(\"tuesday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::erase(m, {
                        <basic_string<i8>>::ctor_0(t_58.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_58.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_62, basic_string<i8>);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[\"monday\"]".as_ptr(),
                    c"1".as_ptr(),
                    SmallMap_16a0::op_index_string_ref(m, {
                        <basic_string<i8>>::ctor_0(t_62.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_62.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_66, basic_string<i8>);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"m[\"wednesday\"]".as_ptr(),
                    c"3".as_ptr(),
                    SmallMap_16a0::op_index_string_ref(m, {
                        <basic_string<i8>>::ctor_0(t_66.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_66.live()
                    }),
                    &3,
                );
            }
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_70, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"tuesday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_70.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_70.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_74, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.erase(\"tuesday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::erase(m, {
                        <basic_string<i8>>::ctor_0(t_74.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_74.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        iter = SmallMap_16a0::base_begin_ab192(m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<7>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"monday\"".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                c"monday".as_ptr() as *const [i8; 7],
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"1".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &1,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_91, basic_string<i8>);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_90.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_91.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_91.live()
                        }),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<10>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"wednesday\"".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).first,
                c"wednesday".as_ptr() as *const [i8; 10],
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"3".as_ptr(),
                &raw const (*iter.base_op_arrow_const_81631()).second,
                &3,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_95, Message);
                    rt::temp!(t_97, AssertHelper);
                    Message::ctor(t_95.p());
                    let a_96 = t_95.live() as *const Message;
                    AssertHelper::ctor(
                        t_97.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        292,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_97.live(), a_96);
                }
            }
        }
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(
                        &raw const iter,
                        SmallMap_16a0::base_end_44b93(m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_101, basic_string<i8>);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_101.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_101.live()
                        }),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            rt::temp!(t_102, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_102.p(), c"thursday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_102.live()) = 4;
        }
        {
            rt::temp!(t_103, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_103.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_103.live()) = 5;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"4u".as_ptr(),
                &SmallMap_16a0::size(m),
                &4,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        298,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::base_empty_const_6cedf(m)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_110, basic_string<i8>);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_110.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_110.live()
                        }),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::UsingFullMap(m)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_111, Message);
                    rt::temp!(t_114, basic_string<i8>);
                    rt::temp!(t_113, AssertHelper);
                    Message::ctor(t_111.p());
                    let a_112 = t_111.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_113.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_114.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_114.live()
                        }),
                    );
                    AssertHelper::op_assign(t_113.live(), a_112);
                }
            }
        }
        {
            rt::temp!(t_115, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_115.p(), c"saturday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_115.live()) = 6;
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::UsingFullMap(m)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_119, basic_string<i8>);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        303,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_119.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_119.live()
                        }),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_120, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"friday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_120.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_120.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_124, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.erase(\"friday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::erase(m, {
                        <basic_string<i8>>::ctor_0(t_124.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_124.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        306,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::UsingFullMap(m)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_128, Message);
                    rt::temp!(t_131, basic_string<i8>);
                    rt::temp!(t_130, AssertHelper);
                    Message::ctor(t_128.p());
                    let a_129 = t_128.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_130.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        307,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_131.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_131.live()
                        }),
                    );
                    AssertHelper::op_assign(t_130.live(), a_129);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_132, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"friday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_132.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_132.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_136, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.erase(\"friday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::erase(m, {
                        <basic_string<i8>>::ctor_0(t_136.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_136.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_137, Message);
                    rt::temp!(t_139, AssertHelper);
                    Message::ctor(t_137.p());
                    let a_138 = t_137.live() as *const Message;
                    AssertHelper::ctor(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_139.live(), a_138);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"4u".as_ptr(),
                &SmallMap_16a0::size(m),
                &4,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_140, Message);
                    rt::temp!(t_142, AssertHelper);
                    Message::ctor(t_140.p());
                    let a_141 = t_140.live() as *const Message;
                    AssertHelper::ctor(
                        t_142.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_142.live(), a_141);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::base_empty_const_6cedf(m)),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_143, Message);
                    rt::temp!(t_146, basic_string<i8>);
                    rt::temp!(t_145, AssertHelper);
                    Message::ctor(t_143.p());
                    let a_144 = t_143.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_145.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_146.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_146.live()
                        }),
                    );
                    AssertHelper::op_assign(t_145.live(), a_144);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_147, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.erase(\"monday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::erase(m, {
                        <basic_string<i8>>::ctor_0(t_147.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_147.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"3u".as_ptr(),
                &SmallMap_16a0::size(m),
                &3,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_151, Message);
                    rt::temp!(t_153, AssertHelper);
                    Message::ctor(t_151.p());
                    let a_152 = t_151.live() as *const Message;
                    AssertHelper::ctor(
                        t_153.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_153.live(), a_152);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::base_empty_const_6cedf(m)),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_157, basic_string<i8>);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_157.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_157.live()
                        }),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        SmallMap_16a0::clear(m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::UsingFullMap(m)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_158, Message);
                    rt::temp!(t_161, basic_string<i8>);
                    rt::temp!(t_160, AssertHelper);
                    Message::ctor(t_158.p());
                    let a_159 = t_158.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_160.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_161.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_161.live()
                        }),
                    );
                    AssertHelper::op_assign(t_160.live(), a_159);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"0u".as_ptr(),
                &SmallMap_16a0::size(m),
                &0,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_162, Message);
                    rt::temp!(t_164, AssertHelper);
                    Message::ctor(t_162.p());
                    let a_163 = t_162.live() as *const Message;
                    AssertHelper::ctor(
                        t_164.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_164.live(), a_163);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::base_empty_const_6cedf(m)),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_165, Message);
                    rt::temp!(t_168, basic_string<i8>);
                    rt::temp!(t_167, AssertHelper);
                    Message::ctor(t_165.p());
                    let a_166 = t_165.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_167.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        320,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_168.live()
                        }),
                    );
                    AssertHelper::op_assign(t_167.live(), a_166);
                }
            }
        }
    }
}

pub static SmallMapTest_Erase_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_Erase_Test_test_info_() {
    *SmallMapTest_Erase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0fc8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Erase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                249,
            ),
            unique_ptr_0fc8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_Erase_Test>>(TestFactoryImpl::<
                    SmallMapTest_Erase_Test,
                >::internal_new_b735d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_Erase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test),
    pub delete: unsafe fn(*mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test),
    pub Setup: unsafe fn(
        *mut SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_vtable {
        destroy: SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, SmallMap_16a0);
        SmallMap_16a0::ctor(m);
        let _m = rt::guard(m);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_1.live()) = 0;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_2.live()) = 1;
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMap_16a0::op_index_string_ref(m, t_3.live()) = 2;
        }
        // Erase first item.
        let mut following_iter = SmallMap_16a0::base_erase_iterator_ref_54c7c(m, &SmallMap_16a0::base_begin_ab192(m));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_iterator_iterator(
                &raw mut gtest_ar,
                c"m.begin()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMap_16a0::base_begin_ab192(m),
                &raw const following_iter,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"m.size()".as_ptr(),
                &2,
                &SmallMap_16a0::size(m),
            );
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"a\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_10.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_10.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_14, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"b\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_14.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_14.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"c\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_18.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_18.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        // Iterate to last item and erase it.
        SmallMap_16a0_iterator::base_op_inc_05b81(&raw mut following_iter);
        following_iter = SmallMap_16a0::base_erase_iterator_ref_54c7c(m, &raw const following_iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.size()".as_ptr(),
                &1,
                &SmallMap_16a0::size(m),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_iterator_iterator(
                &raw mut gtest_ar,
                c"m.end()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMap_16a0::base_end_44b93(m),
                &raw const following_iter,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_28, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"b\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_28.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_28.live()
                    }),
                    &0,
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_32, basic_string<i8>);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"m.count(\"c\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMap_16a0::count(m, {
                        <basic_string<i8>>::ctor_0(t_32.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_32.live()
                    }),
                    &1,
                );
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // Erase remaining item.
        following_iter = SmallMap_16a0::base_erase_iterator_ref_54c7c(m, &SmallMap_16a0::base_begin_ab192(m));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_16a0::base_empty_const_6cedf(m)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        349,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_39.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_39.live()
                        }),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_iterator_iterator(
                &raw mut gtest_ar,
                c"m.end()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMap_16a0::base_end_44b93(m),
                &raw const following_iter,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }
}

pub static SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_test_info_() {
    *SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c34e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EraseReturnsIteratorFollowingRemovedElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    323,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                323,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                323,
            ),
            unique_ptr_c34e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test>,
                >(TestFactoryImpl::<
                    SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test,
                >::internal_new_7f619());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_EraseReturnsIteratorFollowingRemovedElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_NonHashMap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_NonHashMap_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_NonHashMap_Test),
    pub delete: unsafe fn(*mut SmallMapTest_NonHashMap_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_NonHashMap_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_NonHashMap_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_NonHashMap_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_NonHashMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_NonHashMap_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_NonHashMap_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_NonHashMap_Test_vtable {
            destroy: SmallMapTest_NonHashMap_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_NonHashMap_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_NonHashMap_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_NonHashMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_NonHashMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::new();
        let _m = rt::guard(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::empty(
                    &raw const m,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &9) = 2;
        *<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &0) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &9),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &0),
                &5,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::size(&raw const m),
                &2,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::empty(
                    &raw const m,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        363,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::UsingFullMap(&raw const m),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        364,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        let mut iter = <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::begin(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &9,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &2,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        371,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &5,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        375,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::op_dec(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &0,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &5,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        *<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &8) = 23;
        *<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &1234) = 90;
        *<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &-5) = 6;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &9),
                &2,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &0),
                &5,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[1234]".as_ptr(),
                c"90".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &1234),
                &90,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[8]".as_ptr(),
                c"23".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &8),
                &23,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[-5]".as_ptr(),
                c"6".as_ptr(),
                <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::op_index(&raw mut m, &-5),
                &6,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"5u".as_ptr(),
                &<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::size(&raw const m),
                &5,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::empty(
                    &raw const m,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_77, basic_string<i8>);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_77.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_77.live()
                        }),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::UsingFullMap(&raw const m),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        iter = <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::begin(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_85, basic_string<i8>);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_84.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_85.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_85.live()
                        }),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"-5".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &-5,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"6".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &6,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        399,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &0,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &5,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_105, basic_string<i8>);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_104.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        403,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_105.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_105.live()
                        }),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"8".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &8,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"23".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &23,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_115, basic_string<i8>);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_114.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        407,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_115.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_115.live()
                        }),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &9,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &2,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_119, Message);
                    rt::temp!(t_121, AssertHelper);
                    Message::ctor(t_119.p());
                    let a_120 = t_119.live() as *const Message;
                    AssertHelper::ctor(
                        t_121.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_121.live(), a_120);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_122, Message);
                    rt::temp!(t_125, basic_string<i8>);
                    rt::temp!(t_124, AssertHelper);
                    Message::ctor(t_122.p());
                    let a_123 = t_122.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_124.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_125.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_125.live()
                        }),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"1234".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &1234,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_126, Message);
                    rt::temp!(t_128, AssertHelper);
                    Message::ctor(t_126.p());
                    let a_127 = t_126.live() as *const Message;
                    AssertHelper::ctor(
                        t_128.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_128.live(), a_127);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"90".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &90,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_inc_20aad(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_132, Message);
                    rt::temp!(t_135, basic_string<i8>);
                    rt::temp!(t_134, AssertHelper);
                    Message::ctor(t_132.p());
                    let a_133 = t_132.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_134.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_135.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_135.live()
                        }),
                    );
                    AssertHelper::op_assign(t_134.live(), a_133);
                }
            }
        }
        SmallMap_map_i32_i32_4_equal_to_i32_iterator::op_dec(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    !SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_eq_iterator_ref_const_965ef(
                        &raw const iter,
                        <base_SmallMap_9134b<__Cr_equal_to_7c429<i32>>>::end(&raw mut m),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_139, basic_string<i8>);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_138.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_139.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_139.live()
                        }),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"1234".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .first,
                &1234,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_140, Message);
                    rt::temp!(t_142, AssertHelper);
                    Message::ctor(t_140.p());
                    let a_141 = t_140.live() as *const Message;
                    AssertHelper::ctor(
                        t_142.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_142.live(), a_141);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"90".as_ptr(),
                &raw const (*SmallMap_map_i32_i32_4_equal_to_i32_iterator::base_op_arrow_const_fc3ee(&raw const iter))
                    .second,
                &90,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_143, Message);
                    rt::temp!(t_145, AssertHelper);
                    Message::ctor(t_143.p());
                    let a_144 = t_143.live() as *const Message;
                    AssertHelper::ctor(
                        t_145.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        419,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_145.live(), a_144);
                }
            }
        }
    }
}

pub static SmallMapTest_NonHashMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_NonHashMap_Test_test_info_() {
    *SmallMapTest_NonHashMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c53b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonHashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                353,
            ),
            unique_ptr_c53b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_NonHashMap_Test>>(TestFactoryImpl::<
                    SmallMapTest_NonHashMap_Test,
                >::internal_new_a68e8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_NonHashMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_DefaultEqualKeyWorks_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_DefaultEqualKeyWorks_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test),
    pub delete: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_DefaultEqualKeyWorks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_DefaultEqualKeyWorks_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_DefaultEqualKeyWorks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_DefaultEqualKeyWorks_Test_vtable {
        destroy: SmallMapTest_DefaultEqualKeyWorks_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_DefaultEqualKeyWorks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_DefaultEqualKeyWorks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_DefaultEqualKeyWorks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_DefaultEqualKeyWorks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // If these tests compile, they pass. The EXPECT calls are only there to avoid
        // unused variable warnings.
        let mut hm = <base_SmallMap_d1e8f<unordered_map_i32_i32>>::new();
        let _hm = rt::guard(&raw mut hm);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"hm.size()".as_ptr(),
                &0,
                &<base_SmallMap_d1e8f<unordered_map_i32_i32>>::base_size_const_0cf3e(&raw const hm),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        426,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut m = <base_SmallMap_9134b<select_equal_key_map_i32_i32_0_equal_key>>::new();
        let _m = rt::guard(&raw mut m);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.size()".as_ptr(),
                &0,
                &<base_SmallMap_9134b<select_equal_key_map_i32_i32_0_equal_key>>::size(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SmallMapTest_DefaultEqualKeyWorks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_DefaultEqualKeyWorks_Test_test_info_() {
    *SmallMapTest_DefaultEqualKeyWorks_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5f62);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DefaultEqualKeyWorks".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        422,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                    422,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                    422,
                ),
                unique_ptr_5f62::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_DefaultEqualKeyWorks_Test>>(
                        TestFactoryImpl::<SmallMapTest_DefaultEqualKeyWorks_Test>::internal_new_a6946(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SmallMapTest_DefaultEqualKeyWorks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_add_item {
    pub base: unordered_map_i32_i32,
}

impl unordered_map_add_item {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_i32_i32::__Cr_dtor_0fbf7(this as *mut unordered_map_i32_i32); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, item: *const pair<i32, i32>) {
        *(this as *mut unordered_map_i32_i32) = unordered_map_i32_i32::new();
        unordered_map_i32_i32::insert_pair_i32_i32_ref_0(this as *mut unordered_map_i32_i32, item);
    }
}

pub unsafe fn InitMap(map_ctor: *mut unordered_map_add_item) {
    unordered_map_add_item::ctor(map_ctor, &__Cr_make_pair_T_T_525_9be21::<i32, i32>(0, 0));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_add_item_initializer {
    pub item_: i32,
}

impl unordered_map_add_item_initializer {
    #[inline]
    pub unsafe fn new(item_to_add: i32) -> Self { Self { item_: item_to_add } }

    #[inline]
    pub unsafe fn call(this: *const Self, map_ctor: *mut unordered_map_add_item) {
        unordered_map_add_item::ctor(map_ctor, &__Cr_make_pair_T_T_525_a8df9::<i32, i32>((*this).item_, (*this).item_));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_SubclassInitializationWithFunctionPointer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_SubclassInitializationWithFunctionPointer_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test),
    pub delete: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test),
    pub Setup: unsafe fn(
        *mut SmallMapTest_SubclassInitializationWithFunctionPointer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_SubclassInitializationWithFunctionPointer_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_SubclassInitializationWithFunctionPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_SubclassInitializationWithFunctionPointer_Test_vtable {
        destroy: SmallMapTest_SubclassInitializationWithFunctionPointer_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_SubclassInitializationWithFunctionPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_SubclassInitializationWithFunctionPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_SubclassInitializationWithFunctionPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SmallMapTest_SubclassInitializationWithFunctionPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = SmallMap_1524::new_T(Some(InitMap));
        let _m = rt::guard(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_1524::base_empty_const_26417(&raw const m)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        464,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *SmallMap_1524::base_op_index_i32_ref_c8900(&raw mut m, &1) = 1;
        *SmallMap_1524::base_op_index_i32_ref_c8900(&raw mut m, &2) = 2;
        *SmallMap_1524::base_op_index_i32_ref_c8900(&raw mut m, &3) = 3;
        *SmallMap_1524::base_op_index_i32_ref_c8900(&raw mut m, &4) = 4;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"m.size()".as_ptr(),
                &4,
                &SmallMap_1524::base_size_const_deb35(&raw const m),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        471,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.count(0)".as_ptr(),
                &0,
                &SmallMap_1524::count(&raw const m, &0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        472,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        *SmallMap_1524::base_op_index_i32_ref_c8900(&raw mut m, &5) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"m.size()".as_ptr(),
                &6,
                &SmallMap_1524::base_size_const_deb35(&raw const m),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        475,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Our function adds an extra item when we convert to a map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.count(0)".as_ptr(),
                &1,
                &SmallMap_1524::count(&raw const m, &0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static SmallMapTest_SubclassInitializationWithFunctionPointer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_SubclassInitializationWithFunctionPointer_Test_test_info_() {
    *SmallMapTest_SubclassInitializationWithFunctionPointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bdf4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassInitializationWithFunctionPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                459,
            ),
            unique_ptr_bdf4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SmallMapTest_SubclassInitializationWithFunctionPointer_Test>,
                >(TestFactoryImpl::<
                    SmallMapTest_SubclassInitializationWithFunctionPointer_Test,
                >::internal_new_a5322());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_SubclassInitializationWithFunctionPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_SubclassInitializationWithFunctionObject_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_SubclassInitializationWithFunctionObject_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionObject_Test),
    pub delete: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionObject_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionObject_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionObject_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_SubclassInitializationWithFunctionObject_Test),
    pub Setup: unsafe fn(
        *mut SmallMapTest_SubclassInitializationWithFunctionObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_SubclassInitializationWithFunctionObject_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_SubclassInitializationWithFunctionObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_SubclassInitializationWithFunctionObject_Test_vtable {
        destroy: SmallMapTest_SubclassInitializationWithFunctionObject_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_SubclassInitializationWithFunctionObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_SubclassInitializationWithFunctionObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_SubclassInitializationWithFunctionObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SmallMapTest_SubclassInitializationWithFunctionObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = SmallMap_2dbe::new_T(unordered_map_add_item_initializer::new(-1));
        let _m = rt::guard(&raw mut m);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SmallMap_2dbe::base_empty_const_26417(&raw const m)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *SmallMap_2dbe::base_op_index_i32_ref_f0f9f(&raw mut m, &1) = 1;
        *SmallMap_2dbe::base_op_index_i32_ref_f0f9f(&raw mut m, &2) = 2;
        *SmallMap_2dbe::base_op_index_i32_ref_f0f9f(&raw mut m, &3) = 3;
        *SmallMap_2dbe::base_op_index_i32_ref_f0f9f(&raw mut m, &4) = 4;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"m.size()".as_ptr(),
                &4,
                &SmallMap_2dbe::base_size_const_deb35(&raw const m),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.count(-1)".as_ptr(),
                &0,
                &SmallMap_2dbe::count(&raw const m, &-1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        *SmallMap_2dbe::base_op_index_i32_ref_f0f9f(&raw mut m, &5) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"m.size()".as_ptr(),
                &6,
                &SmallMap_2dbe::base_size_const_deb35(&raw const m),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Our functor adds an extra item when we convert to a map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.count(-1)".as_ptr(),
                &1,
                &SmallMap_2dbe::count(&raw const m, &-1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static SmallMapTest_SubclassInitializationWithFunctionObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_SubclassInitializationWithFunctionObject_Test_test_info_() {
    *SmallMapTest_SubclassInitializationWithFunctionObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassInitializationWithFunctionObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                480,
            ),
            unique_ptr_bc07::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SmallMapTest_SubclassInitializationWithFunctionObject_Test>,
                >(TestFactoryImpl::<
                    SmallMapTest_SubclassInitializationWithFunctionObject_Test,
                >::internal_new_f7adb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_SubclassInitializationWithFunctionObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// This class acts as a basic implementation of a move-only type. The canonical
/// example of such a type is scoped_ptr/unique_ptr.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOnlyType<V> {
    pub value_: V,
}

impl MoveOnlyType<i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) { Self::op_assign(this, other); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value_ = (*other).value_;
        (*other).value_ = 0;
        this
    }
}

impl<V: Copy> MoveOnlyType<V> {
    #[inline]
    pub unsafe fn new_T(value: V) -> Self { Self { value_: value } }

    #[inline]
    pub unsafe fn value(this: *const Self) -> V { (*this).value_ }
}

impl MoveOnlyType<usize> {
    #[inline]
    pub unsafe fn ctor_MoveOnlyType_usize_ref(this: *mut Self, other: *mut Self) {
        Self::op_assign_MoveOnlyType_usize_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_MoveOnlyType_usize_ref(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value_ = (*other).value_;
        (*other).value_ = 0;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_MoveOnlyValueType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_MoveOnlyValueType_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test),
    pub delete: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_MoveOnlyValueType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_MoveOnlyValueType_Test_VTABLE: rt::Const<(
    rt::VTable<SmallMapTest_MoveOnlyValueType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTest_MoveOnlyValueType_Test_vtable {
        destroy: SmallMapTest_MoveOnlyValueType_Test::dtor,
        delete: |p0| unsafe {
            SmallMapTest_MoveOnlyValueType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmallMapTest_MoveOnlyValueType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmallMapTest_MoveOnlyValueType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_MoveOnlyValueType_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut m = SmallMap_38ac::new();
        let _m = rt::guard(&raw mut m);
        let mut t_2 = MoveOnlyType::<i32>::new_T(1);
        MoveOnlyType::<i32>::op_assign(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &0), &raw mut t_2);
        let mut t_4 = MoveOnlyType::<i32>::new_T(2);
        MoveOnlyType::<i32>::op_assign(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &1), &raw mut t_4);
        SmallMap_38ac::erase(&raw mut m, &SmallMap_38ac::base_begin_e0c00(&raw mut m));
        // SmallMap will move m[1] to an earlier index in the internal array.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"1u".as_ptr(),
                &SmallMap_38ac::base_size_const_54205(&raw const m),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &1)),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        539,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut t_12 = MoveOnlyType::<i32>::new_T(1);
        MoveOnlyType::<i32>::op_assign(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &0), &raw mut t_12);
        // SmallMap must move the values from the array into the internal std::map.
        let mut t_14 = MoveOnlyType::<i32>::new_T(3);
        MoveOnlyType::<i32>::op_assign(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &2), &raw mut t_14);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"3u".as_ptr(),
                &SmallMap_38ac::base_size_const_54205(&raw const m),
                &3,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[0].value()".as_ptr(),
                c"1".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &0)),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        546,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &1)),
                &2,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        547,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[2].value()".as_ptr(),
                c"3".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &2)),
                &3,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        548,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        SmallMap_38ac::erase(&raw mut m, &SmallMap_38ac::base_begin_e0c00(&raw mut m));
        // SmallMap should also let internal std::map erase with a move-only type.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &SmallMap_38ac::base_size_const_54205(&raw const m),
                &2,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        553,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &1)),
                &2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"m[2].value()".as_ptr(),
                c"3".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMap_38ac::base_op_index_i32_ref_238da(&raw mut m, &2)),
                &3,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static SmallMapTest_MoveOnlyValueType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_MoveOnlyValueType_Test_test_info_() {
    *SmallMapTest_MoveOnlyValueType_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed43);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveOnlyValueType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                530,
            ),
            unique_ptr_ed43::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SmallMapTest_MoveOnlyValueType_Test>>(TestFactoryImpl::<
                        SmallMapTest_MoveOnlyValueType_Test,
                    >::internal_new_a2547(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_MoveOnlyValueType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Emplace_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTest_Emplace_Test_vtable {
    pub destroy: unsafe fn(*mut SmallMapTest_Emplace_Test),
    pub delete: unsafe fn(*mut SmallMapTest_Emplace_Test),
    pub SetUp: unsafe fn(*mut SmallMapTest_Emplace_Test),
    pub TearDown: unsafe fn(*mut SmallMapTest_Emplace_Test),
    pub TestBody: unsafe fn(*mut SmallMapTest_Emplace_Test),
    pub Setup: unsafe fn(*mut SmallMapTest_Emplace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmallMapTest_Emplace_Test_VTABLE: rt::Const<(rt::VTable<SmallMapTest_Emplace_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTest_Emplace_Test_vtable {
            destroy: SmallMapTest_Emplace_Test::dtor,
            delete: |p0| unsafe {
                SmallMapTest_Emplace_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SmallMapTest_Emplace_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SmallMapTest_Emplace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmallMapTest_Emplace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut sm = SmallMap_3b85::new();
        let _sm = rt::guard(&raw mut sm);
        // loop through the transition from small map to map.
        let mut i: usize = 1;
        while i <= 10 {
            // insert an element
            let mut ret_ = SmallMap_3b85::emplace_usize_ref_MoveOnlyType_usize(
                &raw mut sm,
                &raw mut i,
                &mut MoveOnlyType::<usize>::new_T(100usize.wrapping_mul(i)),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ret_.second),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            565,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        SmallMap_3b85_iterator::base_op_eq_iterator_ref_const_965ef(
                            &raw const ret_.first,
                            SmallMap_3b85::find_usize_ref(&raw mut sm, &raw const i),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            566,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const ret_.first)).first,
                    &raw const i,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            567,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"ret.first->second.value()".as_ptr(),
                    c"100 * i".as_ptr(),
                    &MoveOnlyType::<usize>::value(
                        &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const ret_.first)).second,
                    ),
                    &100usize.wrapping_mul(i),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            568,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            // try to insert it again with different value, fails, but we still get an
            // iterator back with the original value.
            pair::<SmallMap_3b85_iterator, bool>::__Cr_op_assign_T_a1b69(
                &raw mut ret_,
                &mut SmallMap_3b85::emplace_usize_ref_MoveOnlyType_usize(
                    &raw mut sm,
                    &raw mut i,
                    &mut MoveOnlyType::<usize>::new_T(i),
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ret_.second),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        SmallMap_3b85_iterator::base_op_eq_iterator_ref_const_965ef(
                            &raw const ret_.first,
                            SmallMap_3b85::find_usize_ref(&raw mut sm, &raw const i),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            574,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const ret_.first)).first,
                    &raw const i,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor(
                            t_25.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            575,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"ret.first->second.value()".as_ptr(),
                    c"100 * i".as_ptr(),
                    &MoveOnlyType::<usize>::value(
                        &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const ret_.first)).second,
                    ),
                    &100usize.wrapping_mul(i),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_26, Message);
                        rt::temp!(t_28, AssertHelper);
                        Message::ctor(t_26.p());
                        let a_27 = t_26.live() as *const Message;
                        AssertHelper::ctor(
                            t_28.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            576,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
            // check the state of the map.
            let mut j: usize = 1;
            while j <= i {
                let it = SmallMap_3b85::find_usize_ref(&raw mut sm, &raw const j);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            !SmallMap_3b85_iterator::base_op_eq_iterator_ref_const_965ef(
                                &raw const it,
                                SmallMap_3b85::base_end_fbda3(&raw mut sm),
                            ),
                        ),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_29, Message);
                            rt::temp!(t_32, basic_string<i8>);
                            rt::temp!(t_31, AssertHelper);
                            Message::ctor(t_29.p());
                            let a_30 = t_29.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_31.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    __size_: 46,
                                    _of: std::marker::PhantomData,
                                },
                                581,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_32.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"it != sm.end()".as_ptr(),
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
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"it->first".as_ptr(),
                        c"j".as_ptr(),
                        &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const it)).first,
                        &raw const j,
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_33, Message);
                            rt::temp!(t_35, AssertHelper);
                            Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const Message;
                            AssertHelper::ctor(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                582,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"it->second.value()".as_ptr(),
                        c"j * 100".as_ptr(),
                        &MoveOnlyType::<usize>::value(
                            &raw const (*SmallMap_3b85_iterator::base_op_arrow_const_945fd(&raw const it)).second,
                        ),
                        &j.wrapping_mul(100),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_36, Message);
                            rt::temp!(t_38, AssertHelper);
                            Message::ctor(t_36.p());
                            let a_37 = t_36.live() as *const Message;
                            AssertHelper::ctor(
                                t_38.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                583,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_38.live(), a_37);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"sm.size()".as_ptr(),
                    c"i".as_ptr(),
                    &SmallMap_3b85::base_size_const_3e44b(&raw const sm),
                    &raw const i,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            585,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(SmallMap_3b85::base_empty_const_bc8bf(&raw const sm)),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_42, Message);
                        rt::temp!(t_45, basic_string<i8>);
                        rt::temp!(t_44, AssertHelper);
                        Message::ctor(t_42.p());
                        let a_43 = t_42.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_44.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            586,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_45.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sm.empty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_45.live()
                            }),
                        );
                        AssertHelper::op_assign(t_44.live(), a_43);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SmallMapTest_Emplace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmallMapTest_Emplace_Test_test_info_() {
    *SmallMapTest_Emplace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ccc_12ccc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Emplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                558,
            ),
            __Cr_unique_ptr_2ccc_12ccc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmallMapTest_Emplace_Test>>(TestFactoryImpl::<
                    SmallMapTest_Emplace_Test,
                >::internal_new_a028c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTest_Emplace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
