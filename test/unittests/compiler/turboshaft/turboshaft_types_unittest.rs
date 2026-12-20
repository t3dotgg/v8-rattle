// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::compiler::turboshaft::types::{
    Float32Type, Float32Type_Special, Float64Type, Float64Type_Special, Type, Word32Type, Word64Type,
    type_resolution_mode,
};
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64};
use crate::src::copies::lib::initializer_list::{
    initializer_list_bool, initializer_list_f32, initializer_list_f64, initializer_list_u32, initializer_list_usize,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_f70a_712_4f70a, __Cr_make_unique_ffee_712_2ffee, __Cr_unique_ptr_39f7_739f7,
    __Cr_unique_ptr_87f3_887f3, make_unique_0eab, make_unique_24de, make_unique_3186, make_unique_8549,
    make_unique_905e, make_unique_ba73, make_unique_e3b3, unique_ptr_6054, unique_ptr_7786, unique_ptr_9532,
    unique_ptr_a505, unique_ptr_b65c, unique_ptr_dcb6, unique_ptr_fb8a,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TurboshaftTypesTest, SuiteApiResolver_TurboshaftTypesTest,
};
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTest),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest),
    pub Setup: unsafe fn(*mut TurboshaftTypesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftTypesTest_vtable {
            destroy: TurboshaftTypesTest::dtor,
            delete: |p0| unsafe {
                TurboshaftTypesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TurboshaftTypesTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const TurboshaftTypesTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word32_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word32_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Word32_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Word32_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Word32_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Word32_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Word32_Test),
    pub Setup: unsafe fn(*mut TurboshaftTypesTest_Word32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Word32_Test_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTest_Word32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftTypesTest_Word32_Test_vtable {
            destroy: TurboshaftTypesTest_Word32_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftTypesTest_Word32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TurboshaftTypesTest_Word32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TurboshaftTypesTest_Word32_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let max_value: u32 = u32::MAX;
        // Complete range
        let t = Word32Type::Any();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        25,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(800),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        26,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(max_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        27,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        28,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, 1}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[0u32, max_value] as *const [u32; 2] as *const u32,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        29,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[3u32, 9, max_value.wrapping_sub(1)] as *const [u32; 3] as *const u32,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        30,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        0,
                        10,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        31,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, 10, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        800,
                        1200,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        32,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(800, 1200, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        1,
                        max_value.wrapping_sub(1),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        33,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        0,
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        34,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        max_value.wrapping_sub(20),
                        20,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        35,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        1000,
                        999,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        36,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(1000, 999, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        37,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        38,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        // Range (non-wrapping)
        let t =
            Word32Type::Range(100, 300, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        44,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(99),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        45,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(99).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(100),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        46,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(100).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(250),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, string);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        47,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(250).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(300),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, string);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        48,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(300).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(301),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, string);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        49,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(301).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 150] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, string);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 150}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[99u32, 100] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, string);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({99, 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[100u32, 105] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, string);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({100, 105}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[150u32, 200, 250] as *const [u32; 3] as *const u32,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, string);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        53,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[150u32, 300] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, string);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({150, 300}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[300u32, 301] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_104, string);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        55,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({300, 301}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_104.live()
                        }),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        50,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, string);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        56,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(50, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        99,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_112, string);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        57,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(99, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_112.live()
                        }),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        100,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, string);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        58,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(100, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        150,
                        250,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, string);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        59,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(150, 250, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        250,
                        300,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_124, string);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_124.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(250, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_124.live()
                        }),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        250,
                        301,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_128, string);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        61,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_128.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(250, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_128.live()
                        }),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        99,
                        301,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_132, string);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_132.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(99, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_132.live()
                        }),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        800,
                        9000,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_136, string);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        63,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_136.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(800, 9000, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_136.live()
                        }),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        max_value.wrapping_sub(100),
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_137, Message);
                    rt::temp!(t_140, string);
                    rt::temp!(t_139, AssertHelper);
                    Message::ctor(t_137.p());
                    let a_138 = t_137.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        65,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_140.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_140.live()
                        }),
                    );
                    AssertHelper::op_assign(t_139.live(), a_138);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        250,
                        200,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_144, string);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        66,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(250, 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_144.live()
                        }),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_148, string);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        67,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_148.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_148.live()
                        }),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_149, Message);
                    rt::temp!(t_152, string);
                    rt::temp!(t_151, AssertHelper);
                    Message::ctor(t_149.p());
                    let a_150 = t_149.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_151.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        68,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_152.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_152.live()
                        }),
                    );
                    AssertHelper::op_assign(t_151.live(), a_150);
                }
            }
        }
        // Range (wrapping)
        let large_value: u32 = max_value.wrapping_sub(1000);
        let t = Word32Type::Range(
            large_value,
            800,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_153, Message);
                    rt::temp!(t_156, string);
                    rt::temp!(t_155, AssertHelper);
                    Message::ctor(t_153.p());
                    let a_154 = t_153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_155.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        75,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_156.live()
                        }),
                    );
                    AssertHelper::op_assign(t_155.live(), a_154);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(800),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_160, string);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        76,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_160.live()
                        }),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(801),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_164, string);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        77,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_164.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(801).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_164.live()
                        }),
                    );
                    AssertHelper::op_assign(t_163.live(), a_162);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(5000),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_165, Message);
                    rt::temp!(t_168, string);
                    rt::temp!(t_167, AssertHelper);
                    Message::ctor(t_165.p());
                    let a_166 = t_165.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_167.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        78,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(5000).IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(large_value.wrapping_sub(1)),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_172, string);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        79,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(large_value - 1).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(large_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_176, string);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        80,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_176.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(large_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_176.live()
                        }),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(large_value.wrapping_add(5)),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_177, Message);
                    rt::temp!(t_180, string);
                    rt::temp!(t_179, AssertHelper);
                    Message::ctor(t_177.p());
                    let a_178 = t_177.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_179.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_180.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(large_value + 5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_180.live()
                        }),
                    );
                    AssertHelper::op_assign(t_179.live(), a_178);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(max_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_181, Message);
                    rt::temp!(t_184, string);
                    rt::temp!(t_183, AssertHelper);
                    Message::ctor(t_181.p());
                    let a_182 = t_181.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_183.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        82,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_184.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_184.live()
                        }),
                    );
                    AssertHelper::op_assign(t_183.live(), a_182);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 800] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_185, Message);
                    rt::temp!(t_188, string);
                    rt::temp!(t_187, AssertHelper);
                    Message::ctor(t_185.p());
                    let a_186 = t_185.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_187.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_188.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, 800}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_188.live()
                        }),
                    );
                    AssertHelper::op_assign(t_187.live(), a_186);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 801] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_189, Message);
                    rt::temp!(t_192, string);
                    rt::temp!(t_191, AssertHelper);
                    Message::ctor(t_189.p());
                    let a_190 = t_189.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_191.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_192.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 801}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_192.live()
                        }),
                    );
                    AssertHelper::op_assign(t_191.live(), a_190);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[0u32, 600, 900] as *const [u32; 3] as *const u32,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_193, Message);
                    rt::temp!(t_196, string);
                    rt::temp!(t_195, AssertHelper);
                    Message::ctor(t_193.p());
                    let a_194 = t_193.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_195.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        85,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_196.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_196.live()
                        }),
                    );
                    AssertHelper::op_assign(t_195.live(), a_194);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[0u32, max_value] as *const [u32; 2] as *const u32,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_197, Message);
                    rt::temp!(t_200, string);
                    rt::temp!(t_199, AssertHelper);
                    Message::ctor(t_197.p());
                    let a_198 = t_197.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_199.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        86,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_200.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_200.live()
                        }),
                    );
                    AssertHelper::op_assign(t_199.live(), a_198);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[100u32, max_value.wrapping_sub(100)] as *const [u32; 2] as *const u32,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_201, Message);
                    rt::temp!(t_204, string);
                    rt::temp!(t_203, AssertHelper);
                    Message::ctor(t_201.p());
                    let a_202 = t_201.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_203.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        87,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_204.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_204.live()
                        }),
                    );
                    AssertHelper::op_assign(t_203.live(), a_202);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[large_value.wrapping_sub(1), large_value.wrapping_add(5)] as *const [u32; 2]
                                as *const u32,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_205, Message);
                    rt::temp!(t_208, string);
                    rt::temp!(t_207, AssertHelper);
                    Message::ctor(t_205.p());
                    let a_206 = t_205.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_207.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        89,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_208.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_208.live()
                        }),
                    );
                    AssertHelper::op_assign(t_207.live(), a_206);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[large_value, large_value.wrapping_add(5), max_value.wrapping_sub(5)]
                                as *const [u32; 3] as *const u32,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_209, Message);
                    rt::temp!(t_212, string);
                    rt::temp!(t_211, AssertHelper);
                    Message::ctor(t_209.p());
                    let a_210 = t_209.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_211.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        92,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_212.p(), &raw const gtest_are_.assertion_result, c"Word32Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_212.live()
                        }),
                    );
                    AssertHelper::op_assign(t_211.live(), a_210);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        0,
                        800,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_213, Message);
                    rt::temp!(t_216, string);
                    rt::temp!(t_215, AssertHelper);
                    Message::ctor(t_213.p());
                    let a_214 = t_213.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_215.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        93,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_216.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_216.live()
                        }),
                    );
                    AssertHelper::op_assign(t_215.live(), a_214);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        100,
                        300,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_217, Message);
                    rt::temp!(t_220, string);
                    rt::temp!(t_219, AssertHelper);
                    Message::ctor(t_217.p());
                    let a_218 = t_217.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_219.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        94,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_220.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(100, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_220.live()
                        }),
                    );
                    AssertHelper::op_assign(t_219.live(), a_218);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        0,
                        801,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_221, Message);
                    rt::temp!(t_224, string);
                    rt::temp!(t_223, AssertHelper);
                    Message::ctor(t_221.p());
                    let a_222 = t_221.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_223.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        95,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_224.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(0, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_224.live()
                        }),
                    );
                    AssertHelper::op_assign(t_223.live(), a_222);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        200,
                        max_value.wrapping_sub(200),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_225, Message);
                    rt::temp!(t_228, string);
                    rt::temp!(t_227, AssertHelper);
                    Message::ctor(t_225.p());
                    let a_226 = t_225.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_227.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        97,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_228.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_228.live()
                        }),
                    );
                    AssertHelper::op_assign(t_227.live(), a_226);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value.wrapping_sub(1),
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_229, Message);
                    rt::temp!(t_232, string);
                    rt::temp!(t_231, AssertHelper);
                    Message::ctor(t_229.p());
                    let a_230 = t_229.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_231.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        99,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_232.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_232.live()
                        }),
                    );
                    AssertHelper::op_assign(t_231.live(), a_230);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value,
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_233, Message);
                    rt::temp!(t_236, string);
                    rt::temp!(t_235, AssertHelper);
                    Message::ctor(t_233.p());
                    let a_234 = t_233.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_235.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        101,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_236.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_236.live()
                        }),
                    );
                    AssertHelper::op_assign(t_235.live(), a_234);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value.wrapping_add(100),
                        max_value.wrapping_sub(100),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_237, Message);
                    rt::temp!(t_240, string);
                    rt::temp!(t_239, AssertHelper);
                    Message::ctor(t_237.p());
                    let a_238 = t_237.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_239.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        103,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_240.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_240.live()
                        }),
                    );
                    AssertHelper::op_assign(t_239.live(), a_238);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value,
                        800,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_241, Message);
                    rt::temp!(t_244, string);
                    rt::temp!(t_243, AssertHelper);
                    Message::ctor(t_241.p());
                    let a_242 = t_241.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_243.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        104,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_244.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_244.live()
                        }),
                    );
                    AssertHelper::op_assign(t_243.live(), a_242);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value.wrapping_add(100),
                        700,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_245, Message);
                    rt::temp!(t_248, string);
                    rt::temp!(t_247, AssertHelper);
                    Message::ctor(t_245.p());
                    let a_246 = t_245.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_247.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_248.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_248.live()
                        }),
                    );
                    AssertHelper::op_assign(t_247.live(), a_246);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value.wrapping_sub(1),
                        799,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_249, Message);
                    rt::temp!(t_252, string);
                    rt::temp!(t_251, AssertHelper);
                    Message::ctor(t_249.p());
                    let a_250 = t_249.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_251.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        108,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_252.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_252.live()
                        }),
                    );
                    AssertHelper::op_assign(t_251.live(), a_250);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        large_value.wrapping_add(1),
                        801,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_253, Message);
                    rt::temp!(t_256, string);
                    rt::temp!(t_255, AssertHelper);
                    Message::ctor(t_253.p());
                    let a_254 = t_253.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_255.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        110,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_256.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_256.live()
                        }),
                    );
                    AssertHelper::op_assign(t_255.live(), a_254);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        5000,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_257, Message);
                    rt::temp!(t_260, string);
                    rt::temp!(t_259, AssertHelper);
                    Message::ctor(t_257.p());
                    let a_258 = t_257.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_259.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_260.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(5000, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_260.live()
                        }),
                    );
                    AssertHelper::op_assign(t_259.live(), a_258);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_261, Message);
                    rt::temp!(t_264, string);
                    rt::temp!(t_263, AssertHelper);
                    Message::ctor(t_261.p());
                    let a_262 = t_261.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_263.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        112,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_264.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_264.live()
                        }),
                    );
                    AssertHelper::op_assign(t_263.live(), a_262);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_265, Message);
                    rt::temp!(t_268, string);
                    rt::temp!(t_267, AssertHelper);
                    Message::ctor(t_265.p());
                    let a_266 = t_265.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_267.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        113,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_268.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_268.live()
                        }),
                    );
                    AssertHelper::op_assign(t_267.live(), a_266);
                }
            }
        }
        // Set
        let _cmp = CmpGTImpl_i32_i32(Word32Type::kMaxSetSize, 2);
        rt::check!(_cmp, V8_Fatal, c"Word32Type::kMaxSetSize > 2");
        let t = Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[4u32, 890] as *const [u32; 2] as *const u32, __size_: 2 },
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_269, Message);
                    rt::temp!(t_272, string);
                    rt::temp!(t_271, AssertHelper);
                    Message::ctor(t_269.p());
                    let a_270 = t_269.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_271.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_272.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_272.live()
                        }),
                    );
                    AssertHelper::op_assign(t_271.live(), a_270);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(3),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_273, Message);
                    rt::temp!(t_276, string);
                    rt::temp!(t_275, AssertHelper);
                    Message::ctor(t_273.p());
                    let a_274 = t_273.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_275.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        121,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_276.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(3).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_276.live()
                        }),
                    );
                    AssertHelper::op_assign(t_275.live(), a_274);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(4),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_277, Message);
                    rt::temp!(t_280, string);
                    rt::temp!(t_279, AssertHelper);
                    Message::ctor(t_277.p());
                    let a_278 = t_277.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_279.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        122,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_280.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(4).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_280.live()
                        }),
                    );
                    AssertHelper::op_assign(t_279.live(), a_278);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(5),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_281, Message);
                    rt::temp!(t_284, string);
                    rt::temp!(t_283, AssertHelper);
                    Message::ctor(t_281.p());
                    let a_282 = t_281.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_283.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        123,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_284.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_284.live()
                        }),
                    );
                    AssertHelper::op_assign(t_283.live(), a_282);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(889),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_285, Message);
                    rt::temp!(t_288, string);
                    rt::temp!(t_287, AssertHelper);
                    Message::ctor(t_285.p());
                    let a_286 = t_285.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_287.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        124,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_288.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(889).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_288.live()
                        }),
                    );
                    AssertHelper::op_assign(t_287.live(), a_286);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Constant(890),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_289, Message);
                    rt::temp!(t_292, string);
                    rt::temp!(t_291, AssertHelper);
                    Message::ctor(t_289.p());
                    let a_290 = t_289.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_291.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        125,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_292.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(890).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_292.live()
                        }),
                    );
                    AssertHelper::op_assign(t_291.live(), a_290);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 4] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_293, Message);
                    rt::temp!(t_296, string);
                    rt::temp!(t_295, AssertHelper);
                    Message::ctor(t_293.p());
                    let a_294 = t_293.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_295.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        126,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_296.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 4}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_296.live()
                        }),
                    );
                    AssertHelper::op_assign(t_295.live(), a_294);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[4u32, 90] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_297, Message);
                    rt::temp!(t_300, string);
                    rt::temp!(t_299, AssertHelper);
                    Message::ctor(t_297.p());
                    let a_298 = t_297.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_299.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        127,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_300.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({4, 90}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_300.live()
                        }),
                    );
                    AssertHelper::op_assign(t_299.live(), a_298);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[4u32, 890] as *const [u32; 2] as *const u32, __size_: 2 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_301, Message);
                    rt::temp!(t_304, string);
                    rt::temp!(t_303, AssertHelper);
                    Message::ctor(t_301.p());
                    let a_302 = t_301.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_303.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_304.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_304.live()
                        }),
                    );
                    AssertHelper::op_assign(t_303.live(), a_302);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 { __begin_: &[0u32, 4, 890] as *const [u32; 3] as *const u32, __size_: 3 },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_305, Message);
                    rt::temp!(t_308, string);
                    rt::temp!(t_307, AssertHelper);
                    Message::ctor(t_305.p());
                    let a_306 = t_305.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_307.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_308.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_308.live()
                        }),
                    );
                    AssertHelper::op_assign(t_307.live(), a_306);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[4u32, 890, 1000] as *const [u32; 3] as *const u32,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_309, Message);
                    rt::temp!(t_312, string);
                    rt::temp!(t_311, AssertHelper);
                    Message::ctor(t_309.p());
                    let a_310 = t_309.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_311.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        130,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_312.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_312.live()
                        }),
                    );
                    AssertHelper::op_assign(t_311.live(), a_310);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Set_initializer_list_u32_ref(
                        initializer_list_u32 {
                            __begin_: &[890u32, max_value] as *const [u32; 2] as *const u32,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_313, Message);
                    rt::temp!(t_316, string);
                    rt::temp!(t_315, AssertHelper);
                    Message::ctor(t_313.p());
                    let a_314 = t_313.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_315.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        131,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_316.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({890, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_316.live()
                        }),
                    );
                    AssertHelper::op_assign(t_315.live(), a_314);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        0,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_317, Message);
                    rt::temp!(t_320, string);
                    rt::temp!(t_319, AssertHelper);
                    Message::ctor(t_317.p());
                    let a_318 = t_317.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_319.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        132,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_320.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(0, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_320.live()
                        }),
                    );
                    AssertHelper::op_assign(t_319.live(), a_318);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        4,
                        890,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_321, Message);
                    rt::temp!(t_324, string);
                    rt::temp!(t_323, AssertHelper);
                    Message::ctor(t_321.p());
                    let a_322 = t_321.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_323.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        133,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_324.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(4, 890, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_324.live()
                        }),
                    );
                    AssertHelper::op_assign(t_323.live(), a_322);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        800,
                        900,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_325, Message);
                    rt::temp!(t_328, string);
                    rt::temp!(t_327, AssertHelper);
                    Message::ctor(t_325.p());
                    let a_326 = t_325.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_327.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        134,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_328.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(800, 900, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_328.live()
                        }),
                    );
                    AssertHelper::op_assign(t_327.live(), a_326);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        800,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_329, Message);
                    rt::temp!(t_332, string);
                    rt::temp!(t_331, AssertHelper);
                    Message::ctor(t_329.p());
                    let a_330 = t_329.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_331.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_332.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(800, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_332.live()
                        }),
                    );
                    AssertHelper::op_assign(t_331.live(), a_330);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        890,
                        4,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_333, Message);
                    rt::temp!(t_336, string);
                    rt::temp!(t_335, AssertHelper);
                    Message::ctor(t_333.p());
                    let a_334 = t_333.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_335.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        136,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_336.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(890, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_336.live()
                        }),
                    );
                    AssertHelper::op_assign(t_335.live(), a_334);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Range(
                        max_value.wrapping_sub(5),
                        4,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_337, Message);
                    rt::temp!(t_340, string);
                    rt::temp!(t_339, AssertHelper);
                    Message::ctor(t_337.p());
                    let a_338 = t_337.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_339.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_340.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_340.live()
                        }),
                    );
                    AssertHelper::op_assign(t_339.live(), a_338);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word32Type::IsSubtypeOf(
                    &Word32Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_341, Message);
                    rt::temp!(t_344, string);
                    rt::temp!(t_343, AssertHelper);
                    Message::ctor(t_341.p());
                    let a_342 = t_341.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_343.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        138,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_344.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_344.live()
                        }),
                    );
                    AssertHelper::op_assign(t_343.live(), a_342);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_345, Message);
                    rt::temp!(t_348, string);
                    rt::temp!(t_347, AssertHelper);
                    Message::ctor(t_345.p());
                    let a_346 = t_345.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_347.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        139,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_348.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_348.live()
                        }),
                    );
                    AssertHelper::op_assign(t_347.live(), a_346);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Word32_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Word32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Word32_Test_test_info_() {
    *TurboshaftTypesTest_Word32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b65c);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                19,
            ),
            unique_ptr_b65c::release({
                *t_4.p() = make_unique_8549();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Word32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word64_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word64_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Word64_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Word64_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Word64_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Word64_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Word64_Test),
    pub Setup: unsafe fn(*mut TurboshaftTypesTest_Word64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Word64_Test_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTest_Word64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftTypesTest_Word64_Test_vtable {
            destroy: TurboshaftTypesTest_Word64_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftTypesTest_Word64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TurboshaftTypesTest_Word64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TurboshaftTypesTest_Word64_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let max_value: usize = usize::MAX;
        // Complete range
        let t = Word64Type::Any();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        149,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(800),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        150,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(max_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        151,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 1] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        152,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, 1}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, max_value] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[3usize, 9, max_value.wrapping_sub(1)] as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        154,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        0,
                        10,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        155,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, 10, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        800,
                        1200,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        156,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(800, 1200, zone()).IsSubtypeOf(t)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        1,
                        max_value.wrapping_sub(1),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        157,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        0,
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        158,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        max_value.wrapping_sub(20),
                        20,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        159,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        1000,
                        999,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        160,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(1000, 999, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        162,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        // Range (non-wrapping)
        let t =
            Word64Type::Range(100, 300, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        168,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(99),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        169,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(99).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(100),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        170,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(100).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(250),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, string);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        171,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(250).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(300),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, string);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        172,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(300).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(301),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, string);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        173,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(301).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 150] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, string);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        174,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 150}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[99usize, 100] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, string);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        175,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({99, 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[100usize, 105] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, string);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        176,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({100, 105}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[150usize, 200, 250] as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, string);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        177,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[150usize, 300] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, string);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        178,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({150, 300}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[300usize, 301] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_104, string);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        179,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({300, 301}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_104.live()
                        }),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        50,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, string);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        180,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(50, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        99,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_112, string);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        181,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(99, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_112.live()
                        }),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        100,
                        150,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, string);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        182,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(100, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        150,
                        250,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, string);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        183,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(150, 250, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        250,
                        300,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_124, string);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        184,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_124.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(250, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_124.live()
                        }),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        250,
                        301,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_128, string);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        185,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_128.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(250, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_128.live()
                        }),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        99,
                        301,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_132, string);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        186,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_132.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(99, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_132.live()
                        }),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        800,
                        9000,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_136, string);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        187,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_136.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 9000, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_136.live()
                        }),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        max_value.wrapping_sub(100),
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_137, Message);
                    rt::temp!(t_140, string);
                    rt::temp!(t_139, AssertHelper);
                    Message::ctor(t_137.p());
                    let a_138 = t_137.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        189,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_140.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_140.live()
                        }),
                    );
                    AssertHelper::op_assign(t_139.live(), a_138);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        250,
                        200,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_144, string);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        190,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(250, 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_144.live()
                        }),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_148, string);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        191,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_148.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_148.live()
                        }),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_149, Message);
                    rt::temp!(t_152, string);
                    rt::temp!(t_151, AssertHelper);
                    Message::ctor(t_149.p());
                    let a_150 = t_149.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_151.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        192,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_152.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_152.live()
                        }),
                    );
                    AssertHelper::op_assign(t_151.live(), a_150);
                }
            }
        }
        // Range (wrapping)
        let large_value: usize = max_value.wrapping_sub(1000);
        let t = Word64Type::Range(
            large_value,
            800,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_153, Message);
                    rt::temp!(t_156, string);
                    rt::temp!(t_155, AssertHelper);
                    Message::ctor(t_153.p());
                    let a_154 = t_153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_155.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        199,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_156.live()
                        }),
                    );
                    AssertHelper::op_assign(t_155.live(), a_154);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(800),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_160, string);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        200,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_160.live()
                        }),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(801),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_164, string);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        201,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_164.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(801).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_164.live()
                        }),
                    );
                    AssertHelper::op_assign(t_163.live(), a_162);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(5000),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_165, Message);
                    rt::temp!(t_168, string);
                    rt::temp!(t_167, AssertHelper);
                    Message::ctor(t_165.p());
                    let a_166 = t_165.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_167.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        202,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(5000).IsSubtypeOf(t)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(large_value.wrapping_sub(1)),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_172, string);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        203,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(large_value - 1).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(large_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_176, string);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        204,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_176.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(large_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_176.live()
                        }),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(large_value.wrapping_add(5)),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_177, Message);
                    rt::temp!(t_180, string);
                    rt::temp!(t_179, AssertHelper);
                    Message::ctor(t_177.p());
                    let a_178 = t_177.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_179.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        205,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_180.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(large_value + 5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_180.live()
                        }),
                    );
                    AssertHelper::op_assign(t_179.live(), a_178);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(max_value),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_181, Message);
                    rt::temp!(t_184, string);
                    rt::temp!(t_183, AssertHelper);
                    Message::ctor(t_181.p());
                    let a_182 = t_181.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_183.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        206,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_184.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_184.live()
                        }),
                    );
                    AssertHelper::op_assign(t_183.live(), a_182);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 800] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_185, Message);
                    rt::temp!(t_188, string);
                    rt::temp!(t_187, AssertHelper);
                    Message::ctor(t_185.p());
                    let a_186 = t_185.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_187.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        207,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_188.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, 800}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_188.live()
                        }),
                    );
                    AssertHelper::op_assign(t_187.live(), a_186);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 801] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_189, Message);
                    rt::temp!(t_192, string);
                    rt::temp!(t_191, AssertHelper);
                    Message::ctor(t_189.p());
                    let a_190 = t_189.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_191.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        208,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_192.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 801}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_192.live()
                        }),
                    );
                    AssertHelper::op_assign(t_191.live(), a_190);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 600, 900] as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_193, Message);
                    rt::temp!(t_196, string);
                    rt::temp!(t_195, AssertHelper);
                    Message::ctor(t_193.p());
                    let a_194 = t_193.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_195.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        209,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_196.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_196.live()
                        }),
                    );
                    AssertHelper::op_assign(t_195.live(), a_194);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, max_value] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_197, Message);
                    rt::temp!(t_200, string);
                    rt::temp!(t_199, AssertHelper);
                    Message::ctor(t_197.p());
                    let a_198 = t_197.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_199.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        210,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_200.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_200.live()
                        }),
                    );
                    AssertHelper::op_assign(t_199.live(), a_198);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[100usize, max_value.wrapping_sub(100)] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_201, Message);
                    rt::temp!(t_204, string);
                    rt::temp!(t_203, AssertHelper);
                    Message::ctor(t_201.p());
                    let a_202 = t_201.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_203.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        211,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_204.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_204.live()
                        }),
                    );
                    AssertHelper::op_assign(t_203.live(), a_202);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[large_value.wrapping_sub(1), large_value.wrapping_add(5)] as *const [usize; 2]
                                as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_205, Message);
                    rt::temp!(t_208, string);
                    rt::temp!(t_207, AssertHelper);
                    Message::ctor(t_205.p());
                    let a_206 = t_205.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_207.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        213,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_208.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_208.live()
                        }),
                    );
                    AssertHelper::op_assign(t_207.live(), a_206);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[large_value, large_value.wrapping_add(5), max_value.wrapping_sub(5)]
                                as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_209, Message);
                    rt::temp!(t_212, string);
                    rt::temp!(t_211, AssertHelper);
                    Message::ctor(t_209.p());
                    let a_210 = t_209.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_211.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        216,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_212.p(), &raw const gtest_are_.assertion_result, c"Word64Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_212.live()
                        }),
                    );
                    AssertHelper::op_assign(t_211.live(), a_210);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        0,
                        800,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_213, Message);
                    rt::temp!(t_216, string);
                    rt::temp!(t_215, AssertHelper);
                    Message::ctor(t_213.p());
                    let a_214 = t_213.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_215.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        217,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_216.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_216.live()
                        }),
                    );
                    AssertHelper::op_assign(t_215.live(), a_214);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        100,
                        300,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_217, Message);
                    rt::temp!(t_220, string);
                    rt::temp!(t_219, AssertHelper);
                    Message::ctor(t_217.p());
                    let a_218 = t_217.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_219.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        218,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_220.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(100, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_220.live()
                        }),
                    );
                    AssertHelper::op_assign(t_219.live(), a_218);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        0,
                        801,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_221, Message);
                    rt::temp!(t_224, string);
                    rt::temp!(t_223, AssertHelper);
                    Message::ctor(t_221.p());
                    let a_222 = t_221.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_223.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        219,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_224.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(0, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_224.live()
                        }),
                    );
                    AssertHelper::op_assign(t_223.live(), a_222);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        200,
                        max_value.wrapping_sub(200),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_225, Message);
                    rt::temp!(t_228, string);
                    rt::temp!(t_227, AssertHelper);
                    Message::ctor(t_225.p());
                    let a_226 = t_225.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_227.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        221,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_228.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_228.live()
                        }),
                    );
                    AssertHelper::op_assign(t_227.live(), a_226);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value.wrapping_sub(1),
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_229, Message);
                    rt::temp!(t_232, string);
                    rt::temp!(t_231, AssertHelper);
                    Message::ctor(t_229.p());
                    let a_230 = t_229.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_231.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        223,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_232.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_232.live()
                        }),
                    );
                    AssertHelper::op_assign(t_231.live(), a_230);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value,
                        max_value,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_233, Message);
                    rt::temp!(t_236, string);
                    rt::temp!(t_235, AssertHelper);
                    Message::ctor(t_233.p());
                    let a_234 = t_233.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_235.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        225,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_236.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_236.live()
                        }),
                    );
                    AssertHelper::op_assign(t_235.live(), a_234);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value.wrapping_add(100),
                        max_value.wrapping_sub(100),
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_237, Message);
                    rt::temp!(t_240, string);
                    rt::temp!(t_239, AssertHelper);
                    Message::ctor(t_237.p());
                    let a_238 = t_237.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_239.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        227,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_240.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_240.live()
                        }),
                    );
                    AssertHelper::op_assign(t_239.live(), a_238);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value,
                        800,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_241, Message);
                    rt::temp!(t_244, string);
                    rt::temp!(t_243, AssertHelper);
                    Message::ctor(t_241.p());
                    let a_242 = t_241.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_243.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        228,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_244.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_244.live()
                        }),
                    );
                    AssertHelper::op_assign(t_243.live(), a_242);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value.wrapping_add(100),
                        700,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_245, Message);
                    rt::temp!(t_248, string);
                    rt::temp!(t_247, AssertHelper);
                    Message::ctor(t_245.p());
                    let a_246 = t_245.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_247.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        230,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_248.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_248.live()
                        }),
                    );
                    AssertHelper::op_assign(t_247.live(), a_246);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value.wrapping_sub(1),
                        799,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_249, Message);
                    rt::temp!(t_252, string);
                    rt::temp!(t_251, AssertHelper);
                    Message::ctor(t_249.p());
                    let a_250 = t_249.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_251.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        232,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_252.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_252.live()
                        }),
                    );
                    AssertHelper::op_assign(t_251.live(), a_250);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        large_value.wrapping_add(1),
                        801,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_253, Message);
                    rt::temp!(t_256, string);
                    rt::temp!(t_255, AssertHelper);
                    Message::ctor(t_253.p());
                    let a_254 = t_253.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_255.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        234,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_256.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_256.live()
                        }),
                    );
                    AssertHelper::op_assign(t_255.live(), a_254);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        5000,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_257, Message);
                    rt::temp!(t_260, string);
                    rt::temp!(t_259, AssertHelper);
                    Message::ctor(t_257.p());
                    let a_258 = t_257.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_259.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        235,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_260.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(5000, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_260.live()
                        }),
                    );
                    AssertHelper::op_assign(t_259.live(), a_258);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_261, Message);
                    rt::temp!(t_264, string);
                    rt::temp!(t_263, AssertHelper);
                    Message::ctor(t_261.p());
                    let a_262 = t_261.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_263.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_264.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_264.live()
                        }),
                    );
                    AssertHelper::op_assign(t_263.live(), a_262);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_265, Message);
                    rt::temp!(t_268, string);
                    rt::temp!(t_267, AssertHelper);
                    Message::ctor(t_265.p());
                    let a_266 = t_265.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_267.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        237,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_268.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_268.live()
                        }),
                    );
                    AssertHelper::op_assign(t_267.live(), a_266);
                }
            }
        }
        // Set
        let _cmp = CmpGTImpl_i32_i32(Word64Type::kMaxSetSize, 2);
        rt::check!(_cmp, V8_Fatal, c"Word64Type::kMaxSetSize > 2");
        let t = Word64Type::Set_initializer_list_usize_ref(
            initializer_list_usize { __begin_: &[4usize, 890] as *const [usize; 2] as *const usize, __size_: 2 },
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(0),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_269, Message);
                    rt::temp!(t_272, string);
                    rt::temp!(t_271, AssertHelper);
                    Message::ctor(t_269.p());
                    let a_270 = t_269.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_271.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        244,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_272.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_272.live()
                        }),
                    );
                    AssertHelper::op_assign(t_271.live(), a_270);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(3),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_273, Message);
                    rt::temp!(t_276, string);
                    rt::temp!(t_275, AssertHelper);
                    Message::ctor(t_273.p());
                    let a_274 = t_273.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_275.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        245,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_276.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(3).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_276.live()
                        }),
                    );
                    AssertHelper::op_assign(t_275.live(), a_274);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(4),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_277, Message);
                    rt::temp!(t_280, string);
                    rt::temp!(t_279, AssertHelper);
                    Message::ctor(t_277.p());
                    let a_278 = t_277.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_279.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        246,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_280.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(4).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_280.live()
                        }),
                    );
                    AssertHelper::op_assign(t_279.live(), a_278);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(5),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_281, Message);
                    rt::temp!(t_284, string);
                    rt::temp!(t_283, AssertHelper);
                    Message::ctor(t_281.p());
                    let a_282 = t_281.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_283.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        247,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_284.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_284.live()
                        }),
                    );
                    AssertHelper::op_assign(t_283.live(), a_282);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(889),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_285, Message);
                    rt::temp!(t_288, string);
                    rt::temp!(t_287, AssertHelper);
                    Message::ctor(t_285.p());
                    let a_286 = t_285.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_287.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        248,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_288.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(889).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_288.live()
                        }),
                    );
                    AssertHelper::op_assign(t_287.live(), a_286);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Constant(890),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_289, Message);
                    rt::temp!(t_292, string);
                    rt::temp!(t_291, AssertHelper);
                    Message::ctor(t_289.p());
                    let a_290 = t_289.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_291.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        249,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_292.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(890).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_292.live()
                        }),
                    );
                    AssertHelper::op_assign(t_291.live(), a_290);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 4] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_293, Message);
                    rt::temp!(t_296, string);
                    rt::temp!(t_295, AssertHelper);
                    Message::ctor(t_293.p());
                    let a_294 = t_293.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_295.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        250,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_296.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 4}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_296.live()
                        }),
                    );
                    AssertHelper::op_assign(t_295.live(), a_294);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[4usize, 90] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_297, Message);
                    rt::temp!(t_300, string);
                    rt::temp!(t_299, AssertHelper);
                    Message::ctor(t_297.p());
                    let a_298 = t_297.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_299.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        251,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_300.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({4, 90}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_300.live()
                        }),
                    );
                    AssertHelper::op_assign(t_299.live(), a_298);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[4usize, 890] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_301, Message);
                    rt::temp!(t_304, string);
                    rt::temp!(t_303, AssertHelper);
                    Message::ctor(t_301.p());
                    let a_302 = t_301.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_303.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        252,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_304.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_304.live()
                        }),
                    );
                    AssertHelper::op_assign(t_303.live(), a_302);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[0usize, 4, 890] as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_305, Message);
                    rt::temp!(t_308, string);
                    rt::temp!(t_307, AssertHelper);
                    Message::ctor(t_305.p());
                    let a_306 = t_305.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_307.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        253,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_308.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_308.live()
                        }),
                    );
                    AssertHelper::op_assign(t_307.live(), a_306);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[4usize, 890, 1000] as *const [usize; 3] as *const usize,
                            __size_: 3,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_309, Message);
                    rt::temp!(t_312, string);
                    rt::temp!(t_311, AssertHelper);
                    Message::ctor(t_309.p());
                    let a_310 = t_309.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_311.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        254,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_312.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_312.live()
                        }),
                    );
                    AssertHelper::op_assign(t_311.live(), a_310);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Set_initializer_list_usize_ref(
                        initializer_list_usize {
                            __begin_: &[890usize, max_value] as *const [usize; 2] as *const usize,
                            __size_: 2,
                        },
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_313, Message);
                    rt::temp!(t_316, string);
                    rt::temp!(t_315, AssertHelper);
                    Message::ctor(t_313.p());
                    let a_314 = t_313.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_315.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        255,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_316.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({890, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_316.live()
                        }),
                    );
                    AssertHelper::op_assign(t_315.live(), a_314);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        0,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_317, Message);
                    rt::temp!(t_320, string);
                    rt::temp!(t_319, AssertHelper);
                    Message::ctor(t_317.p());
                    let a_318 = t_317.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_319.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        256,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_320.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(0, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_320.live()
                        }),
                    );
                    AssertHelper::op_assign(t_319.live(), a_318);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        4,
                        890,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_321, Message);
                    rt::temp!(t_324, string);
                    rt::temp!(t_323, AssertHelper);
                    Message::ctor(t_321.p());
                    let a_322 = t_321.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_323.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        257,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_324.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(4, 890, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_324.live()
                        }),
                    );
                    AssertHelper::op_assign(t_323.live(), a_322);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        800,
                        900,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_325, Message);
                    rt::temp!(t_328, string);
                    rt::temp!(t_327, AssertHelper);
                    Message::ctor(t_325.p());
                    let a_326 = t_325.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_327.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        258,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_328.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 900, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_328.live()
                        }),
                    );
                    AssertHelper::op_assign(t_327.live(), a_326);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        800,
                        100,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_329, Message);
                    rt::temp!(t_332, string);
                    rt::temp!(t_331, AssertHelper);
                    Message::ctor(t_329.p());
                    let a_330 = t_329.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_331.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        259,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_332.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_332.live()
                        }),
                    );
                    AssertHelper::op_assign(t_331.live(), a_330);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        890,
                        4,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_333, Message);
                    rt::temp!(t_336, string);
                    rt::temp!(t_335, AssertHelper);
                    Message::ctor(t_333.p());
                    let a_334 = t_333.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_335.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_336.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(890, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_336.live()
                        }),
                    );
                    AssertHelper::op_assign(t_335.live(), a_334);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Range(
                        max_value.wrapping_sub(5),
                        4,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_337, Message);
                    rt::temp!(t_340, string);
                    rt::temp!(t_339, AssertHelper);
                    Message::ctor(t_337.p());
                    let a_338 = t_337.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_339.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        261,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_340.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_340.live()
                        }),
                    );
                    AssertHelper::op_assign(t_339.live(), a_338);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Word64Type::IsSubtypeOf(
                    &Word64Type::Any(),
                    &raw const t,
                )),
                expected_result: true,
            };
            let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_341, Message);
                    rt::temp!(t_344, string);
                    rt::temp!(t_343, AssertHelper);
                    Message::ctor(t_341.p());
                    let a_342 = t_341.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_343.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        262,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_344.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_344.live()
                        }),
                    );
                    AssertHelper::op_assign(t_343.live(), a_342);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(&raw const t, &raw const t)),
                expected_result: true,
            };
            let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_345, Message);
                    rt::temp!(t_348, string);
                    rt::temp!(t_347, AssertHelper);
                    Message::ctor(t_345.p());
                    let a_346 = t_345.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_347.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        263,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_348.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_348.live()
                        }),
                    );
                    AssertHelper::op_assign(t_347.live(), a_346);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Word64_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Word64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Word64_Test_test_info_() {
    *TurboshaftTypesTest_Word64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcb6);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    143,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                143,
            ),
            unique_ptr_dcb6::release({
                *t_4.p() = make_unique_24de();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Word64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float32_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float32_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Float32_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Float32_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Float32_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Float32_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Float32_Test),
    pub Setup: unsafe fn(*mut TurboshaftTypesTest_Float32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Float32_Test_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTest_Float32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftTypesTest_Float32_Test_vtable {
            destroy: TurboshaftTypesTest_Float32_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftTypesTest_Float32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TurboshaftTypesTest_Float32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TurboshaftTypesTest_Float32_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let large_value: f32 = f32::MAX * 0.99;
        let inf: f32 = f32::INFINITY;
        let kNaN: Float32Type_Special = Float32Type::kNaN;
        let kMinusZero: Float32Type_Special = Float32Type::kMinusZero;
        let kNoSpecialValues: Float32Type_Special = Float32Type::kNoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_1.begin(), range_1.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Any(kNaN | kMinusZero);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, string);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                279,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, string);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                280,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, string);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                281,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(391.113),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, string);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                282,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(391.113f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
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
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[0.13f32, 91.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_18, Message);
                            rt::temp!(t_21, string);
                            rt::temp!(t_20, AssertHelper);
                            Message::ctor(t_18.p());
                            let a_19 = t_18.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_20.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                283,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_21.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_21.live()
                                }),
                            );
                            AssertHelper::op_assign(t_20.live(), a_19);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-100.4f32, large_value] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_25, string);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                285,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_25.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_25.live()
                                }),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, inf] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_29, string);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_28.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                286,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_29.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_29.live()
                                }),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_30, Message);
                            rt::temp!(t_33, string);
                            rt::temp!(t_32, AssertHelper);
                            Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                287,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_33.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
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
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_34, Message);
                            rt::temp!(t_37, string);
                            rt::temp!(t_36, AssertHelper);
                            Message::ctor(t_34.p());
                            let a_35 = t_34.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_36.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                288,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_37.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_37.live()
                                }),
                            );
                            AssertHelper::op_assign(t_36.live(), a_35);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_38, Message);
                            rt::temp!(t_41, string);
                            rt::temp!(t_40, AssertHelper);
                            Message::ctor(t_38.p());
                            let a_39 = t_38.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_40.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                289,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_41.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_41.live()
                                }),
                            );
                            AssertHelper::op_assign(t_40.live(), a_39);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_42, Message);
                            rt::temp!(t_45, string);
                            rt::temp!(t_44, AssertHelper);
                            Message::ctor(t_42.p());
                            let a_43 = t_42.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_44.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                290,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_45.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_46, Message);
                            rt::temp!(t_49, string);
                            rt::temp!(t_48, AssertHelper);
                            Message::ctor(t_46.p());
                            let a_47 = t_46.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_48.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                291,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_49.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_49.live()
                                }),
                            );
                            AssertHelper::op_assign(t_48.live(), a_47);
                        }
                    }
                }
            }
        }
        // Complete range (without NaN)
        {
            let mut t_50 = rt::room!([bool; 2]);
            *(&raw mut t_50 as *mut bool) = false;
            *(&raw mut t_50 as *mut bool).add(1) = true;
            let range_2 = initializer_list_bool { __begin_: &raw mut t_50 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_2.begin(), range_2.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Any(kMinusZero);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_51, Message);
                            rt::temp!(t_54, string);
                            rt::temp!(t_53, AssertHelper);
                            Message::ctor(t_51.p());
                            let a_52 = t_51.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_53.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                298,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_54.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_55, Message);
                            rt::temp!(t_58, string);
                            rt::temp!(t_57, AssertHelper);
                            Message::ctor(t_55.p());
                            let a_56 = t_55.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_57.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                299,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_58.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_58.live()
                                }),
                            );
                            AssertHelper::op_assign(t_57.live(), a_56);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_59, Message);
                            rt::temp!(t_62, string);
                            rt::temp!(t_61, AssertHelper);
                            Message::ctor(t_59.p());
                            let a_60 = t_59.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_61.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                300,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_62.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_62.live()
                                }),
                            );
                            AssertHelper::op_assign(t_61.live(), a_60);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(391.113),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_63, Message);
                            rt::temp!(t_66, string);
                            rt::temp!(t_65, AssertHelper);
                            Message::ctor(t_63.p());
                            let a_64 = t_63.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_65.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                301,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_66.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(391.113f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_66.live()
                                }),
                            );
                            AssertHelper::op_assign(t_65.live(), a_64);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[0.13f32, 91.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_67, Message);
                            rt::temp!(t_69, AssertHelper);
                            Message::ctor(t_67.p());
                            let a_68 = t_67.live() as *const Message;
                            AssertHelper::ctor(
                                t_69.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                303,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_69.live(), a_68);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-100.4f32, large_value] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_70, Message);
                            rt::temp!(t_72, AssertHelper);
                            Message::ctor(t_70.p());
                            let a_71 = t_70.live() as *const Message;
                            AssertHelper::ctor(
                                t_72.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                306,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_72.live(), a_71);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, inf] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_73, Message);
                            rt::temp!(t_75, AssertHelper);
                            Message::ctor(t_73.p());
                            let a_74 = t_73.live() as *const Message;
                            AssertHelper::ctor(
                                t_75.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                308,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_75.live(), a_74);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_76, Message);
                            rt::temp!(t_78, AssertHelper);
                            Message::ctor(t_76.p());
                            let a_77 = t_76.live() as *const Message;
                            AssertHelper::ctor(
                                t_78.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                310,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_78.live(), a_77);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_79, Message);
                            rt::temp!(t_81, AssertHelper);
                            Message::ctor(t_79.p());
                            let a_80 = t_79.live() as *const Message;
                            AssertHelper::ctor(
                                t_81.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                312,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_81.live(), a_80);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_82, Message);
                            rt::temp!(t_84, AssertHelper);
                            Message::ctor(t_82.p());
                            let a_83 = t_82.live() as *const Message;
                            AssertHelper::ctor(
                                t_84.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                314,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_84.live(), a_83);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(&Float32Type::Any(sv), &raw const t),
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_85, Message);
                            rt::temp!(t_87, AssertHelper);
                            Message::ctor(t_85.p());
                            let a_86 = t_85.live() as *const Message;
                            AssertHelper::ctor(
                                t_87.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                315,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_87.live(), a_86);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_88, Message);
                            rt::temp!(t_91, string);
                            rt::temp!(t_90, AssertHelper);
                            Message::ctor(t_88.p());
                            let a_89 = t_88.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_90.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                316,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_91.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_91.live()
                                }),
                            );
                            AssertHelper::op_assign(t_90.live(), a_89);
                        }
                    }
                }
            }
        }
        // Range (with NaN)
        {
            let mut t_92 = rt::room!([bool; 2]);
            *(&raw mut t_92 as *mut bool) = false;
            *(&raw mut t_92 as *mut bool).add(1) = true;
            let range_3 = initializer_list_bool { __begin_: &raw mut t_92 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_3.begin(), range_3.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Range_u32(
                    -1.0,
                    3.14159,
                    kNaN | kMinusZero,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_93, Message);
                            rt::temp!(t_96, string);
                            rt::temp!(t_95, AssertHelper);
                            Message::ctor(t_93.p());
                            let a_94 = t_93.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_95.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                324,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_96.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_96.live()
                                }),
                            );
                            AssertHelper::op_assign(t_95.live(), a_94);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_97, Message);
                            rt::temp!(t_100, string);
                            rt::temp!(t_99, AssertHelper);
                            Message::ctor(t_97.p());
                            let a_98 = t_97.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_99.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                325,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_100.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_100.live()
                                }),
                            );
                            AssertHelper::op_assign(t_99.live(), a_98);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_101, Message);
                            rt::temp!(t_104, string);
                            rt::temp!(t_103, AssertHelper);
                            Message::ctor(t_101.p());
                            let a_102 = t_101.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_103.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                326,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_104.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_104.live()
                                }),
                            );
                            AssertHelper::op_assign(t_103.live(), a_102);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_105, Message);
                            rt::temp!(t_108, string);
                            rt::temp!(t_107, AssertHelper);
                            Message::ctor(t_105.p());
                            let a_106 = t_105.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_107.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                327,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_108.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_108.live()
                                }),
                            );
                            AssertHelper::op_assign(t_107.live(), a_106);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-0.99),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_109, Message);
                            rt::temp!(t_112, string);
                            rt::temp!(t_111, AssertHelper);
                            Message::ctor(t_109.p());
                            let a_110 = t_109.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_111.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                328,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_112.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_112.live()
                                }),
                            );
                            AssertHelper::op_assign(t_111.live(), a_110);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_113, Message);
                            rt::temp!(t_116, string);
                            rt::temp!(t_115, AssertHelper);
                            Message::ctor(t_113.p());
                            let a_114 = t_113.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_115.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                329,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_116.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_116.live()
                                }),
                            );
                            AssertHelper::op_assign(t_115.live(), a_114);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_117, Message);
                            rt::temp!(t_120, string);
                            rt::temp!(t_119, AssertHelper);
                            Message::ctor(t_117.p());
                            let a_118 = t_117.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_119.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                330,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_120.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_120.live()
                                }),
                            );
                            AssertHelper::op_assign(t_119.live(), a_118);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_121, Message);
                            rt::temp!(t_124, string);
                            rt::temp!(t_123, AssertHelper);
                            Message::ctor(t_121.p());
                            let a_122 = t_121.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_123.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                331,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_124.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_124.live()
                                }),
                            );
                            AssertHelper::op_assign(t_123.live(), a_122);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.15),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_125, Message);
                            rt::temp!(t_128, string);
                            rt::temp!(t_127, AssertHelper);
                            Message::ctor(t_125.p());
                            let a_126 = t_125.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_127.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                332,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_128.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_128.live()
                                }),
                            );
                            AssertHelper::op_assign(t_127.live(), a_126);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-0.5f32] as *const [f32; 1] as *const f32,
                                    __size_: 1,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_129, Message);
                            rt::temp!(t_132, string);
                            rt::temp!(t_131, AssertHelper);
                            Message::ctor(t_129.p());
                            let a_130 = t_129.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_131.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                333,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_132.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_132.live()
                                }),
                            );
                            AssertHelper::op_assign(t_131.live(), a_130);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.1f32, 1.5] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_133, Message);
                            rt::temp!(t_136, string);
                            rt::temp!(t_135, AssertHelper);
                            Message::ctor(t_133.p());
                            let a_134 = t_133.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_135.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                334,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_136.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_136.live()
                                }),
                            );
                            AssertHelper::op_assign(t_135.live(), a_134);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-0.9f32, 1.88] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_137, Message);
                            rt::temp!(t_140, string);
                            rt::temp!(t_139, AssertHelper);
                            Message::ctor(t_137.p());
                            let a_138 = t_137.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_139.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                335,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_140.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_140.live()
                                }),
                            );
                            AssertHelper::op_assign(t_139.live(), a_138);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[0.0f32, 3.142] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_141, Message);
                            rt::temp!(t_144, string);
                            rt::temp!(t_143, AssertHelper);
                            Message::ctor(t_141.p());
                            let a_142 = t_141.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_143.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                336,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_144.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_144.live()
                                }),
                            );
                            AssertHelper::op_assign(t_143.live(), a_142);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, 0.3] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_145, Message);
                            rt::temp!(t_148, string);
                            rt::temp!(t_147, AssertHelper);
                            Message::ctor(t_145.p());
                            let a_146 = t_145.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_147.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                337,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_148.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_148.live()
                                }),
                            );
                            AssertHelper::op_assign(t_147.live(), a_146);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_149, Message);
                            rt::temp!(t_152, string);
                            rt::temp!(t_151, AssertHelper);
                            Message::ctor(t_149.p());
                            let a_150 = t_149.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_151.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                338,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_152.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_152.live()
                                }),
                            );
                            AssertHelper::op_assign(t_151.live(), a_150);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.01,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_153, Message);
                            rt::temp!(t_156, string);
                            rt::temp!(t_155, AssertHelper);
                            Message::ctor(t_153.p());
                            let a_154 = t_153.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_155.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                339,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_156.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_156.live()
                                }),
                            );
                            AssertHelper::op_assign(t_155.live(), a_154);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_157, Message);
                            rt::temp!(t_160, string);
                            rt::temp!(t_159, AssertHelper);
                            Message::ctor(t_157.p());
                            let a_158 = t_157.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_159.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                340,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_160.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_160.live()
                                }),
                            );
                            AssertHelper::op_assign(t_159.live(), a_158);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_161, Message);
                            rt::temp!(t_164, string);
                            rt::temp!(t_163, AssertHelper);
                            Message::ctor(t_161.p());
                            let a_162 = t_161.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_163.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                341,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_164.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_164.live()
                                }),
                            );
                            AssertHelper::op_assign(t_163.live(), a_162);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                3.142,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_165, Message);
                            rt::temp!(t_168, string);
                            rt::temp!(t_167, AssertHelper);
                            Message::ctor(t_165.p());
                            let a_166 = t_165.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_167.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                342,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_168.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                3.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_169, Message);
                            rt::temp!(t_172, string);
                            rt::temp!(t_171, AssertHelper);
                            Message::ctor(t_169.p());
                            let a_170 = t_169.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_171.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                343,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_172.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_172.live()
                                }),
                            );
                            AssertHelper::op_assign(t_171.live(), a_170);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_173, Message);
                            rt::temp!(t_176, string);
                            rt::temp!(t_175, AssertHelper);
                            Message::ctor(t_173.p());
                            let a_174 = t_173.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_175.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                344,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_176.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_176.live()
                                }),
                            );
                            AssertHelper::op_assign(t_175.live(), a_174);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_177, Message);
                            rt::temp!(t_180, string);
                            rt::temp!(t_179, AssertHelper);
                            Message::ctor(t_177.p());
                            let a_178 = t_177.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_179.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                345,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_180.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_180.live()
                                }),
                            );
                            AssertHelper::op_assign(t_179.live(), a_178);
                        }
                    }
                }
            }
        }
        // Range (without NaN)
        {
            let mut t_181 = rt::room!([bool; 2]);
            *(&raw mut t_181 as *mut bool) = false;
            *(&raw mut t_181 as *mut bool).add(1) = true;
            let range_4 = initializer_list_bool { __begin_: &raw mut t_181 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_4.begin(), range_4.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Range_u32(
                    -1.0,
                    3.14159,
                    kMinusZero,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_182, Message);
                            rt::temp!(t_185, string);
                            rt::temp!(t_184, AssertHelper);
                            Message::ctor(t_182.p());
                            let a_183 = t_182.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_184.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                352,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_185.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_185.live()
                                }),
                            );
                            AssertHelper::op_assign(t_184.live(), a_183);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_186, Message);
                            rt::temp!(t_189, string);
                            rt::temp!(t_188, AssertHelper);
                            Message::ctor(t_186.p());
                            let a_187 = t_186.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_188.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                353,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_189.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_189.live()
                                }),
                            );
                            AssertHelper::op_assign(t_188.live(), a_187);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_190, Message);
                            rt::temp!(t_193, string);
                            rt::temp!(t_192, AssertHelper);
                            Message::ctor(t_190.p());
                            let a_191 = t_190.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_192.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                354,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_193.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_193.live()
                                }),
                            );
                            AssertHelper::op_assign(t_192.live(), a_191);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_194, Message);
                            rt::temp!(t_197, string);
                            rt::temp!(t_196, AssertHelper);
                            Message::ctor(t_194.p());
                            let a_195 = t_194.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_196.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                355,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_197.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_197.live()
                                }),
                            );
                            AssertHelper::op_assign(t_196.live(), a_195);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-0.99),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_198, Message);
                            rt::temp!(t_201, string);
                            rt::temp!(t_200, AssertHelper);
                            Message::ctor(t_198.p());
                            let a_199 = t_198.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_200.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                356,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_201.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_201.live()
                                }),
                            );
                            AssertHelper::op_assign(t_200.live(), a_199);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_202, Message);
                            rt::temp!(t_205, string);
                            rt::temp!(t_204, AssertHelper);
                            Message::ctor(t_202.p());
                            let a_203 = t_202.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_204.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                357,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_205.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_205.live()
                                }),
                            );
                            AssertHelper::op_assign(t_204.live(), a_203);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_206, Message);
                            rt::temp!(t_209, string);
                            rt::temp!(t_208, AssertHelper);
                            Message::ctor(t_206.p());
                            let a_207 = t_206.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_208.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                358,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_209.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_209.live()
                                }),
                            );
                            AssertHelper::op_assign(t_208.live(), a_207);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_210, Message);
                            rt::temp!(t_213, string);
                            rt::temp!(t_212, AssertHelper);
                            Message::ctor(t_210.p());
                            let a_211 = t_210.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_212.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                359,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_213.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_213.live()
                                }),
                            );
                            AssertHelper::op_assign(t_212.live(), a_211);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.15),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_214, Message);
                            rt::temp!(t_217, string);
                            rt::temp!(t_216, AssertHelper);
                            Message::ctor(t_214.p());
                            let a_215 = t_214.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_216.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                360,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_217.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_217.live()
                                }),
                            );
                            AssertHelper::op_assign(t_216.live(), a_215);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-0.5f32] as *const [f32; 1] as *const f32,
                                    __size_: 1,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_218, Message);
                            rt::temp!(t_220, AssertHelper);
                            Message::ctor(t_218.p());
                            let a_219 = t_218.live() as *const Message;
                            AssertHelper::ctor(
                                t_220.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                361,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_220.live(), a_219);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.1f32, 1.5] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_221, Message);
                            rt::temp!(t_224, string);
                            rt::temp!(t_223, AssertHelper);
                            Message::ctor(t_221.p());
                            let a_222 = t_221.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_223.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                362,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_224.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_224.live()
                                }),
                            );
                            AssertHelper::op_assign(t_223.live(), a_222);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-0.9f32, 1.88] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_225, Message);
                            rt::temp!(t_227, AssertHelper);
                            Message::ctor(t_225.p());
                            let a_226 = t_225.live() as *const Message;
                            AssertHelper::ctor(
                                t_227.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                364,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_227.live(), a_226);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[0.0f32, 3.142] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_228, Message);
                            rt::temp!(t_231, string);
                            rt::temp!(t_230, AssertHelper);
                            Message::ctor(t_228.p());
                            let a_229 = t_228.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_230.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                365,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_231.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_231.live()
                                }),
                            );
                            AssertHelper::op_assign(t_230.live(), a_229);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, 0.3] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_232, Message);
                            rt::temp!(t_235, string);
                            rt::temp!(t_234, AssertHelper);
                            Message::ctor(t_232.p());
                            let a_233 = t_232.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_234.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                366,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_235.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_235.live()
                                }),
                            );
                            AssertHelper::op_assign(t_234.live(), a_233);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_236, Message);
                            rt::temp!(t_239, string);
                            rt::temp!(t_238, AssertHelper);
                            Message::ctor(t_236.p());
                            let a_237 = t_236.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_238.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                367,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_239.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_239.live()
                                }),
                            );
                            AssertHelper::op_assign(t_238.live(), a_237);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.01,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_240, Message);
                            rt::temp!(t_243, string);
                            rt::temp!(t_242, AssertHelper);
                            Message::ctor(t_240.p());
                            let a_241 = t_240.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_242.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                368,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_243.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_243.live()
                                }),
                            );
                            AssertHelper::op_assign(t_242.live(), a_241);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_244, Message);
                            rt::temp!(t_246, AssertHelper);
                            Message::ctor(t_244.p());
                            let a_245 = t_244.live() as *const Message;
                            AssertHelper::ctor(
                                t_246.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                370,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_246.live(), a_245);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_247, Message);
                            rt::temp!(t_249, AssertHelper);
                            Message::ctor(t_247.p());
                            let a_248 = t_247.live() as *const Message;
                            AssertHelper::ctor(
                                t_249.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_249.live(), a_248);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                0.0,
                                3.142,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_250, Message);
                            rt::temp!(t_253, string);
                            rt::temp!(t_252, AssertHelper);
                            Message::ctor(t_250.p());
                            let a_251 = t_250.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_252.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                373,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_253.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_253.live()
                                }),
                            );
                            AssertHelper::op_assign(t_252.live(), a_251);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                3.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_254, Message);
                            rt::temp!(t_257, string);
                            rt::temp!(t_256, AssertHelper);
                            Message::ctor(t_254.p());
                            let a_255 = t_254.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_256.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                374,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_257.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_257.live()
                                }),
                            );
                            AssertHelper::op_assign(t_256.live(), a_255);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_258, Message);
                            rt::temp!(t_261, string);
                            rt::temp!(t_260, AssertHelper);
                            Message::ctor(t_258.p());
                            let a_259 = t_258.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_260.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                375,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_261.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_261.live()
                                }),
                            );
                            AssertHelper::op_assign(t_260.live(), a_259);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_262, Message);
                            rt::temp!(t_265, string);
                            rt::temp!(t_264, AssertHelper);
                            Message::ctor(t_262.p());
                            let a_263 = t_262.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_264.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                376,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_265.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_265.live()
                                }),
                            );
                            AssertHelper::op_assign(t_264.live(), a_263);
                        }
                    }
                }
            }
        }
        // Set (with NaN)
        {
            let mut t_266 = rt::room!([bool; 2]);
            *(&raw mut t_266 as *mut bool) = false;
            *(&raw mut t_266 as *mut bool).add(1) = true;
            let range_5 = initializer_list_bool { __begin_: &raw mut t_266 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_5.begin(), range_5.end()) {
                let sv: u32 = if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Set_initializer_list_f32_ref(
                    initializer_list_f32 { __begin_: &[-1.0f32, 3.14159] as *const [f32; 2] as *const f32, __size_: 2 },
                    kNaN,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_267, Message);
                            rt::temp!(t_270, string);
                            rt::temp!(t_269, AssertHelper);
                            Message::ctor(t_267.p());
                            let a_268 = t_267.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_269.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                383,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_270.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_270.live()
                                }),
                            );
                            AssertHelper::op_assign(t_269.live(), a_268);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_271, Message);
                            rt::temp!(t_274, string);
                            rt::temp!(t_273, AssertHelper);
                            Message::ctor(t_271.p());
                            let a_272 = t_271.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_273.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                384,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_274.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_274.live()
                                }),
                            );
                            AssertHelper::op_assign(t_273.live(), a_272);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_275, Message);
                            rt::temp!(t_278, string);
                            rt::temp!(t_277, AssertHelper);
                            Message::ctor(t_275.p());
                            let a_276 = t_275.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_277.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                385,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_278.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_278.live()
                                }),
                            );
                            AssertHelper::op_assign(t_277.live(), a_276);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_279, Message);
                            rt::temp!(t_282, string);
                            rt::temp!(t_281, AssertHelper);
                            Message::ctor(t_279.p());
                            let a_280 = t_279.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_281.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                386,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_282.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_282.live()
                                }),
                            );
                            AssertHelper::op_assign(t_281.live(), a_280);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_283, Message);
                            rt::temp!(t_286, string);
                            rt::temp!(t_285, AssertHelper);
                            Message::ctor(t_283.p());
                            let a_284 = t_283.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_285.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                387,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_286.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_286.live()
                                }),
                            );
                            AssertHelper::op_assign(t_285.live(), a_284);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_287, Message);
                            rt::temp!(t_290, string);
                            rt::temp!(t_289, AssertHelper);
                            Message::ctor(t_287.p());
                            let a_288 = t_287.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_289.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                388,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_290.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_290.live()
                                }),
                            );
                            AssertHelper::op_assign(t_289.live(), a_288);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.1415),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_291, Message);
                            rt::temp!(t_294, string);
                            rt::temp!(t_293, AssertHelper);
                            Message::ctor(t_291.p());
                            let a_292 = t_291.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_293.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                389,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_294.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_294.live()
                                }),
                            );
                            AssertHelper::op_assign(t_293.live(), a_292);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(inf),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_295, Message);
                            rt::temp!(t_298, string);
                            rt::temp!(t_297, AssertHelper);
                            Message::ctor(t_295.p());
                            let a_296 = t_295.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_297.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                390,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_298.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_298.live()
                                }),
                            );
                            AssertHelper::op_assign(t_297.live(), a_296);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, 0.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_299, Message);
                            rt::temp!(t_302, string);
                            rt::temp!(t_301, AssertHelper);
                            Message::ctor(t_299.p());
                            let a_300 = t_299.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_301.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                391,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_302.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_302.live()
                                }),
                            );
                            AssertHelper::op_assign(t_301.live(), a_300);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.0f32, 0.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_303, Message);
                            rt::temp!(t_306, string);
                            rt::temp!(t_305, AssertHelper);
                            Message::ctor(t_303.p());
                            let a_304 = t_303.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_305.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                392,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_306.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_306.live()
                                }),
                            );
                            AssertHelper::op_assign(t_305.live(), a_304);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.0f32, 3.14159] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_307, Message);
                            rt::temp!(t_310, string);
                            rt::temp!(t_309, AssertHelper);
                            Message::ctor(t_307.p());
                            let a_308 = t_307.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_309.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                393,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_310.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_310.live()
                                }),
                            );
                            AssertHelper::op_assign(t_309.live(), a_308);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[3.14159f32, 3.1416] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_311, Message);
                            rt::temp!(t_314, string);
                            rt::temp!(t_313, AssertHelper);
                            Message::ctor(t_311.p());
                            let a_312 = t_311.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_313.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                395,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_314.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_314.live()
                                }),
                            );
                            AssertHelper::op_assign(t_313.live(), a_312);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_315, Message);
                            rt::temp!(t_318, string);
                            rt::temp!(t_317, AssertHelper);
                            Message::ctor(t_315.p());
                            let a_316 = t_315.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_317.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                396,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_318.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_318.live()
                                }),
                            );
                            AssertHelper::op_assign(t_317.live(), a_316);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.01,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_319, Message);
                            rt::temp!(t_322, string);
                            rt::temp!(t_321, AssertHelper);
                            Message::ctor(t_319.p());
                            let a_320 = t_319.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_321.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                397,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_322.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_322.live()
                                }),
                            );
                            AssertHelper::op_assign(t_321.live(), a_320);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_323, Message);
                            rt::temp!(t_326, string);
                            rt::temp!(t_325, AssertHelper);
                            Message::ctor(t_323.p());
                            let a_324 = t_323.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_325.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                399,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_326.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_326.live()
                                }),
                            );
                            AssertHelper::op_assign(t_325.live(), a_324);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                3.14159,
                                4.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_327, Message);
                            rt::temp!(t_330, string);
                            rt::temp!(t_329, AssertHelper);
                            Message::ctor(t_327.p());
                            let a_328 = t_327.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_329.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                400,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_330.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_330.live()
                                }),
                            );
                            AssertHelper::op_assign(t_329.live(), a_328);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_331, Message);
                            rt::temp!(t_334, string);
                            rt::temp!(t_333, AssertHelper);
                            Message::ctor(t_331.p());
                            let a_332 = t_331.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_333.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                401,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_334.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_334.live()
                                }),
                            );
                            AssertHelper::op_assign(t_333.live(), a_332);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_335, Message);
                            rt::temp!(t_338, string);
                            rt::temp!(t_337, AssertHelper);
                            Message::ctor(t_335.p());
                            let a_336 = t_335.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_337.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                402,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_338.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_338.live()
                                }),
                            );
                            AssertHelper::op_assign(t_337.live(), a_336);
                        }
                    }
                }
            }
        }
        // Set (without NaN)
        {
            let mut t_339 = rt::room!([bool; 2]);
            *(&raw mut t_339 as *mut bool) = false;
            *(&raw mut t_339 as *mut bool).add(1) = true;
            let range_6 = initializer_list_bool { __begin_: &raw mut t_339 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_6.begin(), range_6.end()) {
                let sv: u32 = if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float32Type::Set_initializer_list_f32_ref(
                    initializer_list_f32 { __begin_: &[-1.0f32, 3.14159] as *const [f32; 2] as *const f32, __size_: 2 },
                    kNoSpecialValues,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_340, Message);
                            rt::temp!(t_343, string);
                            rt::temp!(t_342, AssertHelper);
                            Message::ctor(t_340.p());
                            let a_341 = t_340.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_342.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                410,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_343.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_343.live()
                                }),
                            );
                            AssertHelper::op_assign(t_342.live(), a_341);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_344, Message);
                            rt::temp!(t_347, string);
                            rt::temp!(t_346, AssertHelper);
                            Message::ctor(t_344.p());
                            let a_345 = t_344.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_346.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                411,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_347.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_347.live()
                                }),
                            );
                            AssertHelper::op_assign(t_346.live(), a_345);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_348, Message);
                            rt::temp!(t_351, string);
                            rt::temp!(t_350, AssertHelper);
                            Message::ctor(t_348.p());
                            let a_349 = t_348.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_350.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                412,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_351.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_351.live()
                                }),
                            );
                            AssertHelper::op_assign(t_350.live(), a_349);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_352, Message);
                            rt::temp!(t_355, string);
                            rt::temp!(t_354, AssertHelper);
                            Message::ctor(t_352.p());
                            let a_353 = t_352.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_354.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                413,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_355.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_355.live()
                                }),
                            );
                            AssertHelper::op_assign(t_354.live(), a_353);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_356, Message);
                            rt::temp!(t_359, string);
                            rt::temp!(t_358, AssertHelper);
                            Message::ctor(t_356.p());
                            let a_357 = t_356.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_358.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                414,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_359.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_359.live()
                                }),
                            );
                            AssertHelper::op_assign(t_358.live(), a_357);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_360, Message);
                            rt::temp!(t_363, string);
                            rt::temp!(t_362, AssertHelper);
                            Message::ctor(t_360.p());
                            let a_361 = t_360.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_362.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                415,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_363.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_363.live()
                                }),
                            );
                            AssertHelper::op_assign(t_362.live(), a_361);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(3.1415),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_364, Message);
                            rt::temp!(t_367, string);
                            rt::temp!(t_366, AssertHelper);
                            Message::ctor(t_364.p());
                            let a_365 = t_364.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_366.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                416,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_367.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_367.live()
                                }),
                            );
                            AssertHelper::op_assign(t_366.live(), a_365);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Constant(inf),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_368, Message);
                            rt::temp!(t_371, string);
                            rt::temp!(t_370, AssertHelper);
                            Message::ctor(t_368.p());
                            let a_369 = t_368.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_370.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                417,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_371.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_371.live()
                                }),
                            );
                            AssertHelper::op_assign(t_370.live(), a_369);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-inf, 0.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_372, Message);
                            rt::temp!(t_375, string);
                            rt::temp!(t_374, AssertHelper);
                            Message::ctor(t_372.p());
                            let a_373 = t_372.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_374.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                418,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_375.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_375.live()
                                }),
                            );
                            AssertHelper::op_assign(t_374.live(), a_373);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.0f32, 0.0] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_376, Message);
                            rt::temp!(t_379, string);
                            rt::temp!(t_378, AssertHelper);
                            Message::ctor(t_376.p());
                            let a_377 = t_376.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_378.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                419,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_379.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_379.live()
                                }),
                            );
                            AssertHelper::op_assign(t_378.live(), a_377);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[-1.0f32, 3.14159] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_380, Message);
                            rt::temp!(t_382, AssertHelper);
                            Message::ctor(t_380.p());
                            let a_381 = t_380.live() as *const Message;
                            AssertHelper::ctor(
                                t_382.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                421,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_382.live(), a_381);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Set_initializer_list_f32_ref(
                                initializer_list_f32 {
                                    __begin_: &[3.14159f32, 3.1416] as *const [f32; 2] as *const f32,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_383, Message);
                            rt::temp!(t_386, string);
                            rt::temp!(t_385, AssertHelper);
                            Message::ctor(t_383.p());
                            let a_384 = t_383.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_385.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                423,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_386.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_386.live()
                                }),
                            );
                            AssertHelper::op_assign(t_385.live(), a_384);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -inf,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_387, Message);
                            rt::temp!(t_390, string);
                            rt::temp!(t_389, AssertHelper);
                            Message::ctor(t_387.p());
                            let a_388 = t_387.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_389.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                424,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_390.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_390.live()
                                }),
                            );
                            AssertHelper::op_assign(t_389.live(), a_388);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.01,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__88 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_391, Message);
                            rt::temp!(t_394, string);
                            rt::temp!(t_393, AssertHelper);
                            Message::ctor(t_391.p());
                            let a_392 = t_391.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_393.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                425,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_394.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_394.live()
                                }),
                            );
                            AssertHelper::op_assign(t_393.live(), a_392);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                -1.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__89 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_395, Message);
                            rt::temp!(t_398, string);
                            rt::temp!(t_397, AssertHelper);
                            Message::ctor(t_395.p());
                            let a_396 = t_395.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_397.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                427,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_398.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_398.live()
                                }),
                            );
                            AssertHelper::op_assign(t_397.live(), a_396);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Range_u32(
                                3.14159,
                                4.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__90 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_399, Message);
                            rt::temp!(t_402, string);
                            rt::temp!(t_401, AssertHelper);
                            Message::ctor(t_399.p());
                            let a_400 = t_399.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_401.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                428,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_402.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_402.live()
                                }),
                            );
                            AssertHelper::op_assign(t_401.live(), a_400);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                            &Float32Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__91 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_403, Message);
                            rt::temp!(t_406, string);
                            rt::temp!(t_405, AssertHelper);
                            Message::ctor(t_403.p());
                            let a_404 = t_403.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_405.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                429,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_406.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_406.live()
                                }),
                            );
                            AssertHelper::op_assign(t_405.live(), a_404);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__92 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_407, Message);
                            rt::temp!(t_410, string);
                            rt::temp!(t_409, AssertHelper);
                            Message::ctor(t_407.p());
                            let a_408 = t_407.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_409.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                430,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_410.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_410.live()
                                }),
                            );
                            AssertHelper::op_assign(t_409.live(), a_408);
                        }
                    }
                }
            }
        }
        // -0.0f corner cases
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_412 = rt::room!([f32; 2]);
                rt::temp!(t_411, vector_f32);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                        &Float32Type::MinusZero(),
                        &Float32Type::Set(
                            {
                                vector_f32::ctor_initializer_list_f32(
                                    t_411.p(),
                                    initializer_list_f32 {
                                        __begin_: {
                                            t_412 = [0.0, 1.0];
                                            &raw const t_412
                                        } as *const f32,
                                        __size_: 2,
                                    },
                                );
                                t_411.live()
                            },
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                        ),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__93 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_413, Message);
                    rt::temp!(t_416, string);
                    rt::temp!(t_415, AssertHelper);
                    Message::ctor(t_413.p());
                    let a_414 = t_413.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_415.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        436,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_416.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float32Type::MinusZero().IsSubtypeOf( Float32Type::Set({0.0f, 1.0f}, zone()))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_416.live()
                        }),
                    );
                    AssertHelper::op_assign(t_415.live(), a_414);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                    &Float32Type::Constant(0.0),
                    &Float32Type::MinusZero(),
                )),
                expected_result: true,
            };
            let _gtest_are__94 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_417, Message);
                    rt::temp!(t_420, string);
                    rt::temp!(t_419, AssertHelper);
                    Message::ctor(t_417.p());
                    let a_418 = t_417.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_419.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        438,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_420.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float32Type::Constant(0.0f).IsSubtypeOf(Float32Type::MinusZero())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_420.live()
                        }),
                    );
                    AssertHelper::op_assign(t_419.live(), a_418);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                    &Float32Type::Set_initializer_list_f32_ref(
                        initializer_list_f32 { __begin_: &[3.2f32] as *const [f32; 1] as *const f32, __size_: 1 },
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &Float32Type::Range_u32(
                        0.0,
                        4.0,
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__95 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_421, Message);
                    rt::temp!(t_424, string);
                    rt::temp!(t_423, AssertHelper);
                    Message::ctor(t_421.p());
                    let a_422 = t_421.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_423.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        441,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_424.p(), &raw const gtest_are_.assertion_result, c"Float32Type::Set({3.2f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(0.0f, 4.0f, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_424.live()
                        }),
                    );
                    AssertHelper::op_assign(t_423.live(), a_422);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Float32Type::IsSubtypeOf(
                    &Float32Type::Set_initializer_list_f32_ref(
                        initializer_list_f32 { __begin_: &[-1.0f32, 0.0] as *const [f32; 2] as *const f32, __size_: 2 },
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &Float32Type::Range(
                        -inf,
                        0.0,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__96 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_425, Message);
                    rt::temp!(t_428, string);
                    rt::temp!(t_427, AssertHelper);
                    Message::ctor(t_425.p());
                    let a_426 = t_425.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_427.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        443,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_428.p(), &raw const gtest_are_.assertion_result, c"!Float32Type::Set({-1.0f, 0.0f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(-inf, 0.0f, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_428.live()
                        }),
                    );
                    AssertHelper::op_assign(t_427.live(), a_426);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Float32_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Float32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Float32_Test_test_info_() {
    *TurboshaftTypesTest_Float32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_87f3_887f3);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                267,
            ),
            __Cr_unique_ptr_87f3_887f3::release({
                *t_4.p() = __Cr_make_unique_f70a_712_4f70a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Float32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float64_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float64_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Float64_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Float64_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Float64_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Float64_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Float64_Test),
    pub Setup: unsafe fn(*mut TurboshaftTypesTest_Float64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Float64_Test_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTest_Float64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftTypesTest_Float64_Test_vtable {
            destroy: TurboshaftTypesTest_Float64_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftTypesTest_Float64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TurboshaftTypesTest_Float64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TurboshaftTypesTest_Float64_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let large_value: f64 = f64::MAX * 0.99;
        let inf: f64 = f64::INFINITY;
        let kNaN: Float64Type_Special = Float64Type::kNaN;
        let kMinusZero: Float64Type_Special = Float64Type::kMinusZero;
        let kNoSpecialValues: Float64Type_Special = Float64Type::kNoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_1.begin(), range_1.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Any(kNaN | kMinusZero);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, string);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                459,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, string);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                460,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_13, string);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                461,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(391.113),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_14, Message);
                            rt::temp!(t_17, string);
                            rt::temp!(t_16, AssertHelper);
                            Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                462,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_17.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(391.113).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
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
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[0.13f64, 91.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_18, Message);
                            rt::temp!(t_21, string);
                            rt::temp!(t_20, AssertHelper);
                            Message::ctor(t_18.p());
                            let a_19 = t_18.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_20.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                463,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_21.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_21.live()
                                }),
                            );
                            AssertHelper::op_assign(t_20.live(), a_19);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-100.4f64, large_value] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_25, string);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                465,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_25.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_25.live()
                                }),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, inf] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_26, Message);
                            rt::temp!(t_29, string);
                            rt::temp!(t_28, AssertHelper);
                            Message::ctor(t_26.p());
                            let a_27 = t_26.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_28.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                466,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_29.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_29.live()
                                }),
                            );
                            AssertHelper::op_assign(t_28.live(), a_27);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_30, Message);
                            rt::temp!(t_33, string);
                            rt::temp!(t_32, AssertHelper);
                            Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                467,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_33.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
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
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_34, Message);
                            rt::temp!(t_37, string);
                            rt::temp!(t_36, AssertHelper);
                            Message::ctor(t_34.p());
                            let a_35 = t_34.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_36.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                468,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_37.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_37.live()
                                }),
                            );
                            AssertHelper::op_assign(t_36.live(), a_35);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_38, Message);
                            rt::temp!(t_41, string);
                            rt::temp!(t_40, AssertHelper);
                            Message::ctor(t_38.p());
                            let a_39 = t_38.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_40.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                469,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_41.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_41.live()
                                }),
                            );
                            AssertHelper::op_assign(t_40.live(), a_39);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_42, Message);
                            rt::temp!(t_45, string);
                            rt::temp!(t_44, AssertHelper);
                            Message::ctor(t_42.p());
                            let a_43 = t_42.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_44.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                470,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_45.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_46, Message);
                            rt::temp!(t_49, string);
                            rt::temp!(t_48, AssertHelper);
                            Message::ctor(t_46.p());
                            let a_47 = t_46.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_48.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                471,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_49.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_49.live()
                                }),
                            );
                            AssertHelper::op_assign(t_48.live(), a_47);
                        }
                    }
                }
            }
        }
        // Complete range (without NaN)
        {
            let mut t_50 = rt::room!([bool; 2]);
            *(&raw mut t_50 as *mut bool) = false;
            *(&raw mut t_50 as *mut bool).add(1) = true;
            let range_2 = initializer_list_bool { __begin_: &raw mut t_50 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_2.begin(), range_2.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Any(kMinusZero);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_51, Message);
                            rt::temp!(t_54, string);
                            rt::temp!(t_53, AssertHelper);
                            Message::ctor(t_51.p());
                            let a_52 = t_51.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_53.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                478,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_54.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_55, Message);
                            rt::temp!(t_58, string);
                            rt::temp!(t_57, AssertHelper);
                            Message::ctor(t_55.p());
                            let a_56 = t_55.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_57.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                479,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_58.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_58.live()
                                }),
                            );
                            AssertHelper::op_assign(t_57.live(), a_56);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_59, Message);
                            rt::temp!(t_62, string);
                            rt::temp!(t_61, AssertHelper);
                            Message::ctor(t_59.p());
                            let a_60 = t_59.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_61.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                480,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_62.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_62.live()
                                }),
                            );
                            AssertHelper::op_assign(t_61.live(), a_60);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(391.113),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_63, Message);
                            rt::temp!(t_66, string);
                            rt::temp!(t_65, AssertHelper);
                            Message::ctor(t_63.p());
                            let a_64 = t_63.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_65.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                481,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_66.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(391.113).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_66.live()
                                }),
                            );
                            AssertHelper::op_assign(t_65.live(), a_64);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[0.13f64, 91.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_67, Message);
                            rt::temp!(t_69, AssertHelper);
                            Message::ctor(t_67.p());
                            let a_68 = t_67.live() as *const Message;
                            AssertHelper::ctor(
                                t_69.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                483,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_69.live(), a_68);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-100.4f64, large_value] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_70, Message);
                            rt::temp!(t_72, AssertHelper);
                            Message::ctor(t_70.p());
                            let a_71 = t_70.live() as *const Message;
                            AssertHelper::ctor(
                                t_72.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                486,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_72.live(), a_71);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, inf] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_73, Message);
                            rt::temp!(t_75, AssertHelper);
                            Message::ctor(t_73.p());
                            let a_74 = t_73.live() as *const Message;
                            AssertHelper::ctor(
                                t_75.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                488,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_75.live(), a_74);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_76, Message);
                            rt::temp!(t_78, AssertHelper);
                            Message::ctor(t_76.p());
                            let a_77 = t_76.live() as *const Message;
                            AssertHelper::ctor(
                                t_78.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                490,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_78.live(), a_77);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_79, Message);
                            rt::temp!(t_81, AssertHelper);
                            Message::ctor(t_79.p());
                            let a_80 = t_79.live() as *const Message;
                            AssertHelper::ctor(
                                t_81.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                492,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_81.live(), a_80);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_82, Message);
                            rt::temp!(t_84, AssertHelper);
                            Message::ctor(t_82.p());
                            let a_83 = t_82.live() as *const Message;
                            AssertHelper::ctor(
                                t_84.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_84.live(), a_83);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(&Float64Type::Any(sv), &raw const t),
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_85, Message);
                            rt::temp!(t_87, AssertHelper);
                            Message::ctor(t_85.p());
                            let a_86 = t_85.live() as *const Message;
                            AssertHelper::ctor(
                                t_87.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                495,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_87.live(), a_86);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_88, Message);
                            rt::temp!(t_91, string);
                            rt::temp!(t_90, AssertHelper);
                            Message::ctor(t_88.p());
                            let a_89 = t_88.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_90.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                496,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_91.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_91.live()
                                }),
                            );
                            AssertHelper::op_assign(t_90.live(), a_89);
                        }
                    }
                }
            }
        }
        // Range (with NaN)
        {
            let mut t_92 = rt::room!([bool; 2]);
            *(&raw mut t_92 as *mut bool) = false;
            *(&raw mut t_92 as *mut bool).add(1) = true;
            let range_3 = initializer_list_bool { __begin_: &raw mut t_92 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_3.begin(), range_3.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Range_u32(
                    -1.0,
                    3.14159,
                    kNaN | kMinusZero,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_93, Message);
                            rt::temp!(t_96, string);
                            rt::temp!(t_95, AssertHelper);
                            Message::ctor(t_93.p());
                            let a_94 = t_93.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_95.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                504,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_96.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_96.live()
                                }),
                            );
                            AssertHelper::op_assign(t_95.live(), a_94);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_97, Message);
                            rt::temp!(t_100, string);
                            rt::temp!(t_99, AssertHelper);
                            Message::ctor(t_97.p());
                            let a_98 = t_97.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_99.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                505,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_100.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_100.live()
                                }),
                            );
                            AssertHelper::op_assign(t_99.live(), a_98);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_101, Message);
                            rt::temp!(t_104, string);
                            rt::temp!(t_103, AssertHelper);
                            Message::ctor(t_101.p());
                            let a_102 = t_101.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_103.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                506,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_104.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_104.live()
                                }),
                            );
                            AssertHelper::op_assign(t_103.live(), a_102);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_105, Message);
                            rt::temp!(t_108, string);
                            rt::temp!(t_107, AssertHelper);
                            Message::ctor(t_105.p());
                            let a_106 = t_105.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_107.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                507,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_108.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_108.live()
                                }),
                            );
                            AssertHelper::op_assign(t_107.live(), a_106);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-0.99),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_109, Message);
                            rt::temp!(t_112, string);
                            rt::temp!(t_111, AssertHelper);
                            Message::ctor(t_109.p());
                            let a_110 = t_109.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_111.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                508,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_112.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-0.99).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_112.live()
                                }),
                            );
                            AssertHelper::op_assign(t_111.live(), a_110);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_113, Message);
                            rt::temp!(t_116, string);
                            rt::temp!(t_115, AssertHelper);
                            Message::ctor(t_113.p());
                            let a_114 = t_113.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_115.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                509,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_116.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_116.live()
                                }),
                            );
                            AssertHelper::op_assign(t_115.live(), a_114);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_117, Message);
                            rt::temp!(t_120, string);
                            rt::temp!(t_119, AssertHelper);
                            Message::ctor(t_117.p());
                            let a_118 = t_117.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_119.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                510,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_120.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_120.live()
                                }),
                            );
                            AssertHelper::op_assign(t_119.live(), a_118);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_121, Message);
                            rt::temp!(t_124, string);
                            rt::temp!(t_123, AssertHelper);
                            Message::ctor(t_121.p());
                            let a_122 = t_121.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_123.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                511,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_124.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_124.live()
                                }),
                            );
                            AssertHelper::op_assign(t_123.live(), a_122);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.15),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_125, Message);
                            rt::temp!(t_128, string);
                            rt::temp!(t_127, AssertHelper);
                            Message::ctor(t_125.p());
                            let a_126 = t_125.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_127.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                512,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_128.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.15).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_128.live()
                                }),
                            );
                            AssertHelper::op_assign(t_127.live(), a_126);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-0.5f64] as *const [f64; 1] as *const f64,
                                    __size_: 1,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_129, Message);
                            rt::temp!(t_132, string);
                            rt::temp!(t_131, AssertHelper);
                            Message::ctor(t_129.p());
                            let a_130 = t_129.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_131.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                513,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_132.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_132.live()
                                }),
                            );
                            AssertHelper::op_assign(t_131.live(), a_130);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.1f64, 1.5] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_133, Message);
                            rt::temp!(t_136, string);
                            rt::temp!(t_135, AssertHelper);
                            Message::ctor(t_133.p());
                            let a_134 = t_133.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_135.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                514,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_136.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_136.live()
                                }),
                            );
                            AssertHelper::op_assign(t_135.live(), a_134);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-0.9f64, 1.88] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_137, Message);
                            rt::temp!(t_140, string);
                            rt::temp!(t_139, AssertHelper);
                            Message::ctor(t_137.p());
                            let a_138 = t_137.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_139.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                515,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_140.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_140.live()
                                }),
                            );
                            AssertHelper::op_assign(t_139.live(), a_138);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[0.0f64, 3.142] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_141, Message);
                            rt::temp!(t_144, string);
                            rt::temp!(t_143, AssertHelper);
                            Message::ctor(t_141.p());
                            let a_142 = t_141.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_143.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                516,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_144.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_144.live()
                                }),
                            );
                            AssertHelper::op_assign(t_143.live(), a_142);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, 0.3] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_145, Message);
                            rt::temp!(t_148, string);
                            rt::temp!(t_147, AssertHelper);
                            Message::ctor(t_145.p());
                            let a_146 = t_145.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_147.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                517,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_148.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_148.live()
                                }),
                            );
                            AssertHelper::op_assign(t_147.live(), a_146);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_149, Message);
                            rt::temp!(t_152, string);
                            rt::temp!(t_151, AssertHelper);
                            Message::ctor(t_149.p());
                            let a_150 = t_149.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_151.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                518,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_152.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_152.live()
                                }),
                            );
                            AssertHelper::op_assign(t_151.live(), a_150);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.01,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_153, Message);
                            rt::temp!(t_156, string);
                            rt::temp!(t_155, AssertHelper);
                            Message::ctor(t_153.p());
                            let a_154 = t_153.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_155.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                519,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_156.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_156.live()
                                }),
                            );
                            AssertHelper::op_assign(t_155.live(), a_154);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_157, Message);
                            rt::temp!(t_160, string);
                            rt::temp!(t_159, AssertHelper);
                            Message::ctor(t_157.p());
                            let a_158 = t_157.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_159.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                520,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_160.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_160.live()
                                }),
                            );
                            AssertHelper::op_assign(t_159.live(), a_158);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_161, Message);
                            rt::temp!(t_164, string);
                            rt::temp!(t_163, AssertHelper);
                            Message::ctor(t_161.p());
                            let a_162 = t_161.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_163.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                521,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_164.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_164.live()
                                }),
                            );
                            AssertHelper::op_assign(t_163.live(), a_162);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                3.142,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_165, Message);
                            rt::temp!(t_168, string);
                            rt::temp!(t_167, AssertHelper);
                            Message::ctor(t_165.p());
                            let a_166 = t_165.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_167.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                522,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_168.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)".as_ptr(),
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
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                3.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_169, Message);
                            rt::temp!(t_172, string);
                            rt::temp!(t_171, AssertHelper);
                            Message::ctor(t_169.p());
                            let a_170 = t_169.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_171.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                523,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_172.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_172.live()
                                }),
                            );
                            AssertHelper::op_assign(t_171.live(), a_170);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_173, Message);
                            rt::temp!(t_176, string);
                            rt::temp!(t_175, AssertHelper);
                            Message::ctor(t_173.p());
                            let a_174 = t_173.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_175.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                524,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_176.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_176.live()
                                }),
                            );
                            AssertHelper::op_assign(t_175.live(), a_174);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_177, Message);
                            rt::temp!(t_180, string);
                            rt::temp!(t_179, AssertHelper);
                            Message::ctor(t_177.p());
                            let a_178 = t_177.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_179.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                525,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_180.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_180.live()
                                }),
                            );
                            AssertHelper::op_assign(t_179.live(), a_178);
                        }
                    }
                }
            }
        }
        // Range (without NaN)
        {
            let mut t_181 = rt::room!([bool; 2]);
            *(&raw mut t_181 as *mut bool) = false;
            *(&raw mut t_181 as *mut bool).add(1) = true;
            let range_4 = initializer_list_bool { __begin_: &raw mut t_181 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_4.begin(), range_4.end()) {
                let sv: u32 = kMinusZero | if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Range_u32(
                    -1.0,
                    3.14159,
                    kMinusZero,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_182, Message);
                            rt::temp!(t_185, string);
                            rt::temp!(t_184, AssertHelper);
                            Message::ctor(t_182.p());
                            let a_183 = t_182.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_184.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                532,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_185.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_185.live()
                                }),
                            );
                            AssertHelper::op_assign(t_184.live(), a_183);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_186, Message);
                            rt::temp!(t_189, string);
                            rt::temp!(t_188, AssertHelper);
                            Message::ctor(t_186.p());
                            let a_187 = t_186.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_188.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                533,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_189.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_189.live()
                                }),
                            );
                            AssertHelper::op_assign(t_188.live(), a_187);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_190, Message);
                            rt::temp!(t_193, string);
                            rt::temp!(t_192, AssertHelper);
                            Message::ctor(t_190.p());
                            let a_191 = t_190.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_192.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                534,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_193.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_193.live()
                                }),
                            );
                            AssertHelper::op_assign(t_192.live(), a_191);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_194, Message);
                            rt::temp!(t_197, string);
                            rt::temp!(t_196, AssertHelper);
                            Message::ctor(t_194.p());
                            let a_195 = t_194.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_196.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                535,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_197.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_197.live()
                                }),
                            );
                            AssertHelper::op_assign(t_196.live(), a_195);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-0.99),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_198, Message);
                            rt::temp!(t_201, string);
                            rt::temp!(t_200, AssertHelper);
                            Message::ctor(t_198.p());
                            let a_199 = t_198.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_200.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                536,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_201.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-0.99).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_201.live()
                                }),
                            );
                            AssertHelper::op_assign(t_200.live(), a_199);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::MinusZero(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_202, Message);
                            rt::temp!(t_205, string);
                            rt::temp!(t_204, AssertHelper);
                            Message::ctor(t_202.p());
                            let a_203 = t_202.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_204.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                537,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_205.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_205.live()
                                }),
                            );
                            AssertHelper::op_assign(t_204.live(), a_203);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(0.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_206, Message);
                            rt::temp!(t_209, string);
                            rt::temp!(t_208, AssertHelper);
                            Message::ctor(t_206.p());
                            let a_207 = t_206.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_208.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                538,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_209.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_209.live()
                                }),
                            );
                            AssertHelper::op_assign(t_208.live(), a_207);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_210, Message);
                            rt::temp!(t_213, string);
                            rt::temp!(t_212, AssertHelper);
                            Message::ctor(t_210.p());
                            let a_211 = t_210.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_212.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                539,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_213.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_213.live()
                                }),
                            );
                            AssertHelper::op_assign(t_212.live(), a_211);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.15),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_214, Message);
                            rt::temp!(t_217, string);
                            rt::temp!(t_216, AssertHelper);
                            Message::ctor(t_214.p());
                            let a_215 = t_214.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_216.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                540,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_217.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.15).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_217.live()
                                }),
                            );
                            AssertHelper::op_assign(t_216.live(), a_215);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-0.5f64] as *const [f64; 1] as *const f64,
                                    __size_: 1,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_218, Message);
                            rt::temp!(t_220, AssertHelper);
                            Message::ctor(t_218.p());
                            let a_219 = t_218.live() as *const Message;
                            AssertHelper::ctor(
                                t_220.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                541,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_220.live(), a_219);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.1f64, 1.5] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_221, Message);
                            rt::temp!(t_224, string);
                            rt::temp!(t_223, AssertHelper);
                            Message::ctor(t_221.p());
                            let a_222 = t_221.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_223.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                542,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_224.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_224.live()
                                }),
                            );
                            AssertHelper::op_assign(t_223.live(), a_222);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-0.9f64, 1.88] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_225, Message);
                            rt::temp!(t_227, AssertHelper);
                            Message::ctor(t_225.p());
                            let a_226 = t_225.live() as *const Message;
                            AssertHelper::ctor(
                                t_227.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                544,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_227.live(), a_226);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[0.0f64, 3.142] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_228, Message);
                            rt::temp!(t_231, string);
                            rt::temp!(t_230, AssertHelper);
                            Message::ctor(t_228.p());
                            let a_229 = t_228.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_230.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                545,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_231.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_231.live()
                                }),
                            );
                            AssertHelper::op_assign(t_230.live(), a_229);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, 0.3] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_232, Message);
                            rt::temp!(t_235, string);
                            rt::temp!(t_234, AssertHelper);
                            Message::ctor(t_232.p());
                            let a_233 = t_232.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_234.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                546,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_235.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_235.live()
                                }),
                            );
                            AssertHelper::op_assign(t_234.live(), a_233);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_236, Message);
                            rt::temp!(t_239, string);
                            rt::temp!(t_238, AssertHelper);
                            Message::ctor(t_236.p());
                            let a_237 = t_236.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_238.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                547,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_239.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_239.live()
                                }),
                            );
                            AssertHelper::op_assign(t_238.live(), a_237);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.01,
                                0.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_240, Message);
                            rt::temp!(t_243, string);
                            rt::temp!(t_242, AssertHelper);
                            Message::ctor(t_240.p());
                            let a_241 = t_240.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_242.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                548,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_243.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_243.live()
                                }),
                            );
                            AssertHelper::op_assign(t_242.live(), a_241);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_244, Message);
                            rt::temp!(t_246, AssertHelper);
                            Message::ctor(t_244.p());
                            let a_245 = t_244.live() as *const Message;
                            AssertHelper::ctor(
                                t_246.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                550,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_246.live(), a_245);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_247, Message);
                            rt::temp!(t_249, AssertHelper);
                            Message::ctor(t_247.p());
                            let a_248 = t_247.live() as *const Message;
                            AssertHelper::ctor(
                                t_249.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                552,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_249.live(), a_248);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                0.0,
                                3.142,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_250, Message);
                            rt::temp!(t_253, string);
                            rt::temp!(t_252, AssertHelper);
                            Message::ctor(t_250.p());
                            let a_251 = t_250.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_252.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                553,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_253.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_253.live()
                                }),
                            );
                            AssertHelper::op_assign(t_252.live(), a_251);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                3.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_254, Message);
                            rt::temp!(t_257, string);
                            rt::temp!(t_256, AssertHelper);
                            Message::ctor(t_254.p());
                            let a_255 = t_254.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_256.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                554,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_257.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_257.live()
                                }),
                            );
                            AssertHelper::op_assign(t_256.live(), a_255);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_258, Message);
                            rt::temp!(t_261, string);
                            rt::temp!(t_260, AssertHelper);
                            Message::ctor(t_258.p());
                            let a_259 = t_258.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_260.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                555,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_261.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_261.live()
                                }),
                            );
                            AssertHelper::op_assign(t_260.live(), a_259);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_262, Message);
                            rt::temp!(t_265, string);
                            rt::temp!(t_264, AssertHelper);
                            Message::ctor(t_262.p());
                            let a_263 = t_262.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_264.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                556,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_265.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_265.live()
                                }),
                            );
                            AssertHelper::op_assign(t_264.live(), a_263);
                        }
                    }
                }
            }
        }
        // Set (with NaN)
        {
            let mut t_266 = rt::room!([bool; 2]);
            *(&raw mut t_266 as *mut bool) = false;
            *(&raw mut t_266 as *mut bool).add(1) = true;
            let range_5 = initializer_list_bool { __begin_: &raw mut t_266 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_5.begin(), range_5.end()) {
                let sv: u32 = if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Set_initializer_list_f64_ref(
                    initializer_list_f64 { __begin_: &[-1.0f64, 3.14159] as *const [f64; 2] as *const f64, __size_: 2 },
                    kNaN,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_267, Message);
                            rt::temp!(t_270, string);
                            rt::temp!(t_269, AssertHelper);
                            Message::ctor(t_267.p());
                            let a_268 = t_267.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_269.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                563,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_270.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_270.live()
                                }),
                            );
                            AssertHelper::op_assign(t_269.live(), a_268);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_271, Message);
                            rt::temp!(t_274, string);
                            rt::temp!(t_273, AssertHelper);
                            Message::ctor(t_271.p());
                            let a_272 = t_271.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_273.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                564,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_274.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_274.live()
                                }),
                            );
                            AssertHelper::op_assign(t_273.live(), a_272);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_275, Message);
                            rt::temp!(t_278, string);
                            rt::temp!(t_277, AssertHelper);
                            Message::ctor(t_275.p());
                            let a_276 = t_275.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_277.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                565,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_278.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_278.live()
                                }),
                            );
                            AssertHelper::op_assign(t_277.live(), a_276);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_279, Message);
                            rt::temp!(t_282, string);
                            rt::temp!(t_281, AssertHelper);
                            Message::ctor(t_279.p());
                            let a_280 = t_279.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_281.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                566,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_282.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_282.live()
                                }),
                            );
                            AssertHelper::op_assign(t_281.live(), a_280);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_283, Message);
                            rt::temp!(t_286, string);
                            rt::temp!(t_285, AssertHelper);
                            Message::ctor(t_283.p());
                            let a_284 = t_283.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_285.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                567,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_286.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_286.live()
                                }),
                            );
                            AssertHelper::op_assign(t_285.live(), a_284);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_287, Message);
                            rt::temp!(t_290, string);
                            rt::temp!(t_289, AssertHelper);
                            Message::ctor(t_287.p());
                            let a_288 = t_287.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_289.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                568,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_290.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_290.live()
                                }),
                            );
                            AssertHelper::op_assign(t_289.live(), a_288);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.1415),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_291, Message);
                            rt::temp!(t_294, string);
                            rt::temp!(t_293, AssertHelper);
                            Message::ctor(t_291.p());
                            let a_292 = t_291.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_293.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                569,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_294.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_294.live()
                                }),
                            );
                            AssertHelper::op_assign(t_293.live(), a_292);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(inf),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_295, Message);
                            rt::temp!(t_298, string);
                            rt::temp!(t_297, AssertHelper);
                            Message::ctor(t_295.p());
                            let a_296 = t_295.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_297.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                570,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_298.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_298.live()
                                }),
                            );
                            AssertHelper::op_assign(t_297.live(), a_296);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, 0.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_299, Message);
                            rt::temp!(t_302, string);
                            rt::temp!(t_301, AssertHelper);
                            Message::ctor(t_299.p());
                            let a_300 = t_299.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_301.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                571,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_302.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_302.live()
                                }),
                            );
                            AssertHelper::op_assign(t_301.live(), a_300);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.0f64, 0.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_303, Message);
                            rt::temp!(t_306, string);
                            rt::temp!(t_305, AssertHelper);
                            Message::ctor(t_303.p());
                            let a_304 = t_303.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_305.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                572,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_306.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_306.live()
                                }),
                            );
                            AssertHelper::op_assign(t_305.live(), a_304);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.0f64, 3.14159] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_307, Message);
                            rt::temp!(t_310, string);
                            rt::temp!(t_309, AssertHelper);
                            Message::ctor(t_307.p());
                            let a_308 = t_307.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_309.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                573,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_310.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_310.live()
                                }),
                            );
                            AssertHelper::op_assign(t_309.live(), a_308);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[3.14159f64, 3.1416] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_311, Message);
                            rt::temp!(t_314, string);
                            rt::temp!(t_313, AssertHelper);
                            Message::ctor(t_311.p());
                            let a_312 = t_311.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_313.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                575,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_314.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_314.live()
                                }),
                            );
                            AssertHelper::op_assign(t_313.live(), a_312);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_315, Message);
                            rt::temp!(t_318, string);
                            rt::temp!(t_317, AssertHelper);
                            Message::ctor(t_315.p());
                            let a_316 = t_315.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_317.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                576,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_318.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_318.live()
                                }),
                            );
                            AssertHelper::op_assign(t_317.live(), a_316);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.01,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_319, Message);
                            rt::temp!(t_322, string);
                            rt::temp!(t_321, AssertHelper);
                            Message::ctor(t_319.p());
                            let a_320 = t_319.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_321.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                577,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_322.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_322.live()
                                }),
                            );
                            AssertHelper::op_assign(t_321.live(), a_320);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_323, Message);
                            rt::temp!(t_326, string);
                            rt::temp!(t_325, AssertHelper);
                            Message::ctor(t_323.p());
                            let a_324 = t_323.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_325.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                578,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_326.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_326.live()
                                }),
                            );
                            AssertHelper::op_assign(t_325.live(), a_324);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                3.14159,
                                4.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_327, Message);
                            rt::temp!(t_330, string);
                            rt::temp!(t_329, AssertHelper);
                            Message::ctor(t_327.p());
                            let a_328 = t_327.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_329.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                579,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_330.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_330.live()
                                }),
                            );
                            AssertHelper::op_assign(t_329.live(), a_328);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_331, Message);
                            rt::temp!(t_334, string);
                            rt::temp!(t_333, AssertHelper);
                            Message::ctor(t_331.p());
                            let a_332 = t_331.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_333.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                580,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_334.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_334.live()
                                }),
                            );
                            AssertHelper::op_assign(t_333.live(), a_332);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_335, Message);
                            rt::temp!(t_338, string);
                            rt::temp!(t_337, AssertHelper);
                            Message::ctor(t_335.p());
                            let a_336 = t_335.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_337.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                581,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_338.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_338.live()
                                }),
                            );
                            AssertHelper::op_assign(t_337.live(), a_336);
                        }
                    }
                }
            }
        }
        // Set (without NaN)
        {
            let mut t_339 = rt::room!([bool; 2]);
            *(&raw mut t_339 as *mut bool) = false;
            *(&raw mut t_339 as *mut bool).add(1) = true;
            let range_6 = initializer_list_bool { __begin_: &raw mut t_339 as *const bool, __size_: 2 };
            for with_nan in rt::values(range_6.begin(), range_6.end()) {
                let sv: u32 = if with_nan { kNaN } else { kNoSpecialValues };
                let t = Float64Type::Set_initializer_list_f64_ref(
                    initializer_list_f64 { __begin_: &[-1.0f64, 3.14159] as *const [f64; 2] as *const f64, __size_: 2 },
                    kNoSpecialValues,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::NaN(),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_340, Message);
                            rt::temp!(t_343, string);
                            rt::temp!(t_342, AssertHelper);
                            Message::ctor(t_340.p());
                            let a_341 = t_340.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_342.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                588,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_343.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_343.live()
                                }),
                            );
                            AssertHelper::op_assign(t_342.live(), a_341);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-100.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_344, Message);
                            rt::temp!(t_347, string);
                            rt::temp!(t_346, AssertHelper);
                            Message::ctor(t_344.p());
                            let a_345 = t_344.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_346.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                589,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_347.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_347.live()
                                }),
                            );
                            AssertHelper::op_assign(t_346.live(), a_345);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.01),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_348, Message);
                            rt::temp!(t_351, string);
                            rt::temp!(t_350, AssertHelper);
                            Message::ctor(t_348.p());
                            let a_349 = t_348.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_350.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                590,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_351.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_351.live()
                                }),
                            );
                            AssertHelper::op_assign(t_350.live(), a_349);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(-1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_352, Message);
                            rt::temp!(t_355, string);
                            rt::temp!(t_354, AssertHelper);
                            Message::ctor(t_352.p());
                            let a_353 = t_352.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_354.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                591,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_355.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_355.live()
                                }),
                            );
                            AssertHelper::op_assign(t_354.live(), a_353);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(1.0),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_356, Message);
                            rt::temp!(t_359, string);
                            rt::temp!(t_358, AssertHelper);
                            Message::ctor(t_356.p());
                            let a_357 = t_356.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_358.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                592,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_359.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_359.live()
                                }),
                            );
                            AssertHelper::op_assign(t_358.live(), a_357);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.14159),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_360, Message);
                            rt::temp!(t_363, string);
                            rt::temp!(t_362, AssertHelper);
                            Message::ctor(t_360.p());
                            let a_361 = t_360.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_362.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                593,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_363.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_363.live()
                                }),
                            );
                            AssertHelper::op_assign(t_362.live(), a_361);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(3.1415),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_364, Message);
                            rt::temp!(t_367, string);
                            rt::temp!(t_366, AssertHelper);
                            Message::ctor(t_364.p());
                            let a_365 = t_364.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_366.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                594,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_367.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_367.live()
                                }),
                            );
                            AssertHelper::op_assign(t_366.live(), a_365);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Constant(inf),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_368, Message);
                            rt::temp!(t_371, string);
                            rt::temp!(t_370, AssertHelper);
                            Message::ctor(t_368.p());
                            let a_369 = t_368.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_370.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                595,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_371.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_371.live()
                                }),
                            );
                            AssertHelper::op_assign(t_370.live(), a_369);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-inf, 0.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_372, Message);
                            rt::temp!(t_375, string);
                            rt::temp!(t_374, AssertHelper);
                            Message::ctor(t_372.p());
                            let a_373 = t_372.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_374.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                596,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_375.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_375.live()
                                }),
                            );
                            AssertHelper::op_assign(t_374.live(), a_373);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.0f64, 0.0] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_376, Message);
                            rt::temp!(t_379, string);
                            rt::temp!(t_378, AssertHelper);
                            Message::ctor(t_376.p());
                            let a_377 = t_376.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_378.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                597,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_379.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_379.live()
                                }),
                            );
                            AssertHelper::op_assign(t_378.live(), a_377);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[-1.0f64, 3.14159] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_380, Message);
                            rt::temp!(t_382, AssertHelper);
                            Message::ctor(t_380.p());
                            let a_381 = t_380.live() as *const Message;
                            AssertHelper::ctor(
                                t_382.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                599,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_382.live(), a_381);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Set_initializer_list_f64_ref(
                                initializer_list_f64 {
                                    __begin_: &[3.14159f64, 3.1416] as *const [f64; 2] as *const f64,
                                    __size_: 2,
                                },
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_383, Message);
                            rt::temp!(t_386, string);
                            rt::temp!(t_385, AssertHelper);
                            Message::ctor(t_383.p());
                            let a_384 = t_383.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_385.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                601,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_386.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_386.live()
                                }),
                            );
                            AssertHelper::op_assign(t_385.live(), a_384);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -inf,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_387, Message);
                            rt::temp!(t_390, string);
                            rt::temp!(t_389, AssertHelper);
                            Message::ctor(t_387.p());
                            let a_388 = t_387.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_389.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                602,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_390.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_390.live()
                                }),
                            );
                            AssertHelper::op_assign(t_389.live(), a_388);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.01,
                                -1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__88 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_391, Message);
                            rt::temp!(t_394, string);
                            rt::temp!(t_393, AssertHelper);
                            Message::ctor(t_391.p());
                            let a_392 = t_391.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_393.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                603,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_394.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_394.live()
                                }),
                            );
                            AssertHelper::op_assign(t_393.live(), a_392);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                -1.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__89 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_395, Message);
                            rt::temp!(t_398, string);
                            rt::temp!(t_397, AssertHelper);
                            Message::ctor(t_395.p());
                            let a_396 = t_395.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_397.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                604,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_398.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_398.live()
                                }),
                            );
                            AssertHelper::op_assign(t_397.live(), a_396);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Range_u32(
                                3.14159,
                                4.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__90 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_399, Message);
                            rt::temp!(t_402, string);
                            rt::temp!(t_401, AssertHelper);
                            Message::ctor(t_399.p());
                            let a_400 = t_399.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_401.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                605,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_402.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_402.live()
                                }),
                            );
                            AssertHelper::op_assign(t_401.live(), a_400);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                            &Float64Type::Any(sv),
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__91 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_403, Message);
                            rt::temp!(t_406, string);
                            rt::temp!(t_405, AssertHelper);
                            Message::ctor(t_403.p());
                            let a_404 = t_403.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_405.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                606,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_406.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_406.live()
                                }),
                            );
                            AssertHelper::op_assign(t_405.live(), a_404);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                            &raw const t,
                            &raw const t,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__92 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_407, Message);
                            rt::temp!(t_410, string);
                            rt::temp!(t_409, AssertHelper);
                            Message::ctor(t_407.p());
                            let a_408 = t_407.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_409.p(),
                                TestPartResult::kNonFatalFailure,
                                string_view {
                                    __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"
                                        .as_ptr(),
                                    __size_: 69,
                                },
                                607,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_410.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_410.live()
                                }),
                            );
                            AssertHelper::op_assign(t_409.live(), a_408);
                        }
                    }
                }
            }
        }
        // -0.0 corner cases
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_412 = rt::room!([f64; 2]);
                rt::temp!(t_411, vector_f64);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                        &Float64Type::MinusZero(),
                        &Float64Type::Set(
                            {
                                vector_f64::ctor_initializer_list_f64(
                                    t_411.p(),
                                    initializer_list_f64 {
                                        __begin_: {
                                            t_412 = [0.0, 1.0];
                                            &raw const t_412
                                        } as *const f64,
                                        __size_: 2,
                                    },
                                );
                                t_411.live()
                            },
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                        ),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__93 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_413, Message);
                    rt::temp!(t_416, string);
                    rt::temp!(t_415, AssertHelper);
                    Message::ctor(t_413.p());
                    let a_414 = t_413.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_415.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        613,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_416.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float64Type::MinusZero().IsSubtypeOf( Float64Type::Set({0.0, 1.0}, zone()))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_416.live()
                        }),
                    );
                    AssertHelper::op_assign(t_415.live(), a_414);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!Float64Type::IsSubtypeOf(
                    &Float64Type::Constant(0.0),
                    &Float64Type::MinusZero(),
                )),
                expected_result: true,
            };
            let _gtest_are__94 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_417, Message);
                    rt::temp!(t_420, string);
                    rt::temp!(t_419, AssertHelper);
                    Message::ctor(t_417.p());
                    let a_418 = t_417.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_419.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        615,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_420.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float64Type::Constant(0.0).IsSubtypeOf(Float64Type::MinusZero())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_420.live()
                        }),
                    );
                    AssertHelper::op_assign(t_419.live(), a_418);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                    &Float64Type::Set_initializer_list_f64_ref(
                        initializer_list_f64 { __begin_: &[3.2f64] as *const [f64; 1] as *const f64, __size_: 1 },
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &Float64Type::Range_u32(
                        0.0,
                        4.0,
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__95 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_421, Message);
                    rt::temp!(t_424, string);
                    rt::temp!(t_423, AssertHelper);
                    Message::ctor(t_421.p());
                    let a_422 = t_421.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_423.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        618,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_424.p(), &raw const gtest_are_.assertion_result, c"Float64Type::Set({3.2}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(0.0, 4.0, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_424.live()
                        }),
                    );
                    AssertHelper::op_assign(t_423.live(), a_422);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                    &Float64Type::Set_initializer_list_f64_ref(
                        initializer_list_f64 { __begin_: &[0.0f64] as *const [f64; 1] as *const f64, __size_: 1 },
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                    &Float64Type::Range_u32(
                        -inf,
                        0.0,
                        kMinusZero,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__96 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_425, Message);
                    rt::temp!(t_428, string);
                    rt::temp!(t_427, AssertHelper);
                    Message::ctor(t_425.p());
                    let a_426 = t_425.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_427.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        621,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_428.p(), &raw const gtest_are_.assertion_result, c"Float64Type::Set({0.0}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(-inf, 0.0, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_428.live()
                        }),
                    );
                    AssertHelper::op_assign(t_427.live(), a_426);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Float64_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Float64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Float64_Test_test_info_() {
    *TurboshaftTypesTest_Float64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a505);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    447,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                447,
            ),
            unique_ptr_a505::release({
                *t_4.p() = make_unique_0eab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Float64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word32LeastUpperBound_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word32LeastUpperBound_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftTypesTest_Word32LeastUpperBound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Word32LeastUpperBound_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTest_Word32LeastUpperBound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftTypesTest_Word32LeastUpperBound_Test_vtable {
        destroy: TurboshaftTypesTest_Word32LeastUpperBound_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftTypesTest_Word32LeastUpperBound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftTypesTest_Word32LeastUpperBound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftTypesTest_Word32LeastUpperBound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let CheckLubIs = TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda { this_: this };
        let lhs =
            Word32Type::Range(100, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(50, 350, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(50, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(150, 600, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(100, 600, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(150, 350, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &raw const lhs,
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(350, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(100, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(400, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Any(),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(600, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(600, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(300, 150, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Any(),
        );
        let lhs = Word32Type::Constant(18);
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Constant(1119),
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[18u32, 1119] as *const [u32; 2] as *const u32, __size_: 2 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Constant(0),
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[0u32, 18] as *const [u32; 2] as *const u32, __size_: 2 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(40, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(18, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Range(4, 90, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word32Type::Range(4, 90, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[0u32, 1, 2, 3] as *const [u32; 4] as *const u32, __size_: 4 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[0u32, 1, 2, 3, 18] as *const [u32; 5] as *const u32, __size_: 5 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word32Type::Constant(u32::MAX),
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[18u32, u32::MAX] as *const [u32; 2] as *const u32, __size_: 2 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Word32LeastUpperBound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Word32LeastUpperBound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Word32LeastUpperBound_Test_test_info_() {
    *TurboshaftTypesTest_Word32LeastUpperBound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_39f7_739f7);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word32LeastUpperBound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    625,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                625,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                625,
            ),
            __Cr_unique_ptr_39f7_739f7::release({
                *t_4.p() = make_unique_905e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Word32LeastUpperBound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda {
    pub this_: *mut TurboshaftTypesTest_Word32LeastUpperBound_Test,
}

impl TurboshaftTypesTest_Word32LeastUpperBound_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *const Word32Type, rhs: *const Word32Type, expected: *const Word32Type) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::IsSubtypeOf(
                    expected,
                    &Word32Type::LeastUpperBound(
                        lhs,
                        rhs,
                        TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        629,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Word32Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word64LeastUpperBound_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word64LeastUpperBound_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftTypesTest_Word64LeastUpperBound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Word64LeastUpperBound_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTest_Word64LeastUpperBound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftTypesTest_Word64LeastUpperBound_Test_vtable {
        destroy: TurboshaftTypesTest_Word64LeastUpperBound_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftTypesTest_Word64LeastUpperBound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftTypesTest_Word64LeastUpperBound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftTypesTest_Word64LeastUpperBound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let CheckLubIs = TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda { this_: this };
        let lhs =
            Word64Type::Range(100, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(50, 350, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(50, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(150, 600, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(100, 600, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(150, 350, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &raw const lhs,
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(350, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(100, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(400, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Any(),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(600, 0, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(600, 400, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(300, 150, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Any(),
        );
        let lhs = Word64Type::Constant(18);
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Constant(1119),
            &Word64Type::Set_initializer_list_usize_ref(
                initializer_list_usize { __begin_: &[18usize, 1119] as *const [usize; 2] as *const usize, __size_: 2 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Constant(0),
            &Word64Type::Set_initializer_list_usize_ref(
                initializer_list_usize { __begin_: &[0usize, 18] as *const [usize; 2] as *const usize, __size_: 2 },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(40, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(18, 100, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(4, 90, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Range(4, 90, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Range(0, 3, TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
            &Word64Type::Set_initializer_list_usize_ref(
                initializer_list_usize {
                    __begin_: &[0usize, 1, 2, 3, 18] as *const [usize; 5] as *const usize,
                    __size_: 5,
                },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Word64Type::Constant(usize::MAX),
            &Word64Type::Set_initializer_list_usize_ref(
                initializer_list_usize {
                    __begin_: &[18usize, usize::MAX] as *const [usize; 2] as *const usize,
                    __size_: 2,
                },
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Word64LeastUpperBound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Word64LeastUpperBound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Word64LeastUpperBound_Test_test_info_() {
    *TurboshaftTypesTest_Word64LeastUpperBound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6054);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Word64LeastUpperBound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    666,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                666,
            ),
            unique_ptr_6054::release({
                *t_4.p() = __Cr_make_unique_ffee_712_2ffee();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Word64LeastUpperBound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda {
    pub this_: *mut TurboshaftTypesTest_Word64LeastUpperBound_Test,
}

impl TurboshaftTypesTest_Word64LeastUpperBound_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *const Word64Type, rhs: *const Word64Type, expected: *const Word64Type) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::IsSubtypeOf(
                    expected,
                    &Word64Type::LeastUpperBound(
                        lhs,
                        rhs,
                        TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        670,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Word64Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float32LeastUpperBound_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float32LeastUpperBound_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftTypesTest_Float32LeastUpperBound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Float32LeastUpperBound_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTest_Float32LeastUpperBound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftTypesTest_Float32LeastUpperBound_Test_vtable {
        destroy: TurboshaftTypesTest_Float32LeastUpperBound_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftTypesTest_Float32LeastUpperBound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftTypesTest_Float32LeastUpperBound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftTypesTest_Float32LeastUpperBound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let CheckLubIs = TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda { this_: this };
        let kNaN: Float32Type_Special = Float32Type::kNaN;
        let lhs = Float32Type::Range(
            -32.19,
            94.07,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::NaN(),
            &Float32Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Constant(0.0),
            &raw const lhs,
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range(
                -19.9,
                31.29,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range(
                -91.22,
                -40.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Range(
                -91.22,
                94.07,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range(
                0.0,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Range(
                -32.19,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range_u32(
                -100.0,
                100.0,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Range_u32(
                -100.0,
                100.0,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        let lhs = Float32Type::Constant(-0.04);
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::NaN(),
            &Float32Type::Set_initializer_list_f32_ref(
                initializer_list_f32 { __begin_: &[-0.04f32] as *const [f32; 1] as *const f32, __size_: 1 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        {
            let mut t_2 = rt::room!([f32; 2]);
            rt::temp!(t_1, vector_f32);
            TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
                &raw const CheckLubIs,
                &raw const lhs,
                &Float32Type::Constant(17.14),
                &Float32Type::Set(
                    {
                        vector_f32::ctor_initializer_list_f32(
                            t_1.p(),
                            initializer_list_f32 {
                                __begin_: {
                                    t_2 = [-0.04, 17.14];
                                    &raw const t_2
                                } as *const f32,
                                __size_: 2,
                            },
                        );
                        t_1.live()
                    },
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
        }
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Range(
                -75.4,
                -12.7,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Range(
                -75.4,
                -0.04,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float32Type::Set_initializer_list_f32_ref(
                initializer_list_f32 { __begin_: &[0.04f32] as *const [f32; 1] as *const f32, __size_: 1 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::Set_initializer_list_f32_ref(
                initializer_list_f32 { __begin_: &[-0.04f32, 0.04] as *const [f32; 2] as *const f32, __size_: 2 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Float32LeastUpperBound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Float32LeastUpperBound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Float32LeastUpperBound_Test_test_info_() {
    *TurboshaftTypesTest_Float32LeastUpperBound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7786);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float32LeastUpperBound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    707,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                707,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                707,
            ),
            unique_ptr_7786::release({
                *t_4.p() = make_unique_ba73();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Float32LeastUpperBound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda {
    pub this_: *mut TurboshaftTypesTest_Float32LeastUpperBound_Test,
}

impl TurboshaftTypesTest_Float32LeastUpperBound_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: *const Float32Type,
        rhs: *const Float32Type,
        expected: *const Float32Type,
    ) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Float32Type::IsSubtypeOf(
                    expected,
                    &Float32Type::LeastUpperBound(
                        lhs,
                        rhs,
                        TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        711,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Float32Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float64LeastUpperBound_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float64LeastUpperBound_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftTypesTest_Float64LeastUpperBound_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_Float64LeastUpperBound_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTest_Float64LeastUpperBound_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftTypesTest_Float64LeastUpperBound_Test_vtable {
        destroy: TurboshaftTypesTest_Float64LeastUpperBound_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftTypesTest_Float64LeastUpperBound_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftTypesTest_Float64LeastUpperBound_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftTypesTest_Float64LeastUpperBound_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let CheckLubIs = TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda { this_: this };
        let kNaN: Float64Type_Special = Float64Type::kNaN;
        let lhs = Float64Type::Range(
            -32.19,
            94.07,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::NaN(),
            &Float64Type::Range_u32(
                -32.19,
                94.07,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Constant(0.0),
            &raw const lhs,
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range(
                -19.9,
                31.29,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range(
                -91.22,
                -40.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Range(
                -91.22,
                94.07,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range(
                0.0,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Range(
                -32.19,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range_u32(
                -100.0,
                100.0,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Range_u32(
                -100.0,
                100.0,
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        let lhs = Float64Type::Constant(-0.04);
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &raw const lhs,
            &raw const lhs,
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::NaN(),
            &Float64Type::Set_initializer_list_f64_ref(
                initializer_list_f64 { __begin_: &[-0.04f64] as *const [f64; 1] as *const f64, __size_: 1 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        {
            let mut t_2 = rt::room!([f64; 2]);
            rt::temp!(t_1, vector_f64);
            TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
                &raw const CheckLubIs,
                &raw const lhs,
                &Float64Type::Constant(17.14),
                &Float64Type::Set(
                    {
                        vector_f64::ctor_initializer_list_f64(
                            t_1.p(),
                            initializer_list_f64 {
                                __begin_: {
                                    t_2 = [-0.04, 17.14];
                                    &raw const t_2
                                } as *const f64,
                                __size_: 2,
                            },
                        );
                        t_1.live()
                    },
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                ),
            );
        }
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Range(
                -75.4,
                -12.7,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Range(
                -75.4,
                -0.04,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda::call(
            &raw const CheckLubIs,
            &raw const lhs,
            &Float64Type::Set_initializer_list_f64_ref(
                initializer_list_f64 { __begin_: &[0.04f64] as *const [f64; 1] as *const f64, __size_: 1 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::Set_initializer_list_f64_ref(
                initializer_list_f64 { __begin_: &[-0.04f64, 0.04] as *const [f64; 2] as *const f64, __size_: 2 },
                kNaN,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_Float64LeastUpperBound_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_Float64LeastUpperBound_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_Float64LeastUpperBound_Test_test_info_() {
    *TurboshaftTypesTest_Float64LeastUpperBound_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9532);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Float64LeastUpperBound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    746,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                746,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                746,
            ),
            unique_ptr_9532::release({
                *t_4.p() = make_unique_e3b3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_Float64LeastUpperBound_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda {
    pub this_: *mut TurboshaftTypesTest_Float64LeastUpperBound_Test,
}

impl TurboshaftTypesTest_Float64LeastUpperBound_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        expected: *const Float64Type,
    ) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Float64Type::IsSubtypeOf(
                    expected,
                    &Float64Type::LeastUpperBound(
                        lhs,
                        rhs,
                        TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        750,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Float64Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_WordIntersectWrappingRanges_Test {
    pub base: TurboshaftTypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest_WordIntersectWrappingRanges_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test),
    pub SetUp: unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test),
    pub TearDown: unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test),
    pub TestBody: unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftTypesTest_WordIntersectWrappingRanges_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftTypesTest_WordIntersectWrappingRanges_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTest_WordIntersectWrappingRanges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftTypesTest_WordIntersectWrappingRanges_Test_vtable {
        destroy: TurboshaftTypesTest_WordIntersectWrappingRanges_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftTypesTest_WordIntersectWrappingRanges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TurboshaftTypesTest_WordIntersectWrappingRanges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftTypesTest_WordIntersectWrappingRanges_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let max32: u32 = u32::MAX;
        // Case 1: Disjoint wrapping ranges (no overlap in the middle):
        // lhs: |-------|                        |---|
        //           lhs_to (50)          lhs_from (max - 100)
        //
        // rhs: |---|                   |------------|
        //       rhs_to (20)      rhs_from (max - 200)
        //
        // res: |---|                            |---|
        //       res_to (20)             res_from (max - 100)
        let lhs = Word32Type::Range(
            max32.wrapping_sub(100),
            50,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::Range(
            max32.wrapping_sub(200),
            20,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const lhs)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        800,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const rhs)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        801,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        let res = Word32Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kPreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsWord32(&raw const res)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        805,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(Type::AsWord32(&raw const res))),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        806,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().is_wrapping()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::Equals(
                    Type::AsWord32(&raw const res),
                    &Word32Type::Range(
                        max32.wrapping_sub(100),
                        20,
                        TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        808,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Equals(Word32Type::Range(max32 - 100, 20, zone()))".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(Type::AsWord32(&raw const res), 0)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        809,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(0)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(Type::AsWord32(&raw const res), 20)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        810,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(20)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(Type::AsWord32(&raw const res), 21)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        811,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(21)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res),
                    max32.wrapping_sub(101),
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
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
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        812,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 101)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res),
                    max32.wrapping_sub(100),
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        813,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 100)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res),
                    max32,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        814,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        // Case 2: Overlapping wrapping ranges (producing 3 disconnected intervals):
        // lhs: |-------------------|               |
        //                       lhs_to          lhs_from (max)
        //
        // rhs: |-------|    |----------------------|
        //           rhs_to rhs_from
        //
        // res: |-------|    |------|               |
        //       (not representable as a single range)
        //
        // Middle interval [2126514467, 2438280307] is in both lhs and rhs.
        let lhs = Word32Type::Range(
            u32::MAX,
            2438280307,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::Range(
            2126514467,
            829474146,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const lhs)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        831,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const rhs)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        832,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        // In PreciseOrInvalid mode, must return Invalid since 3 intervals cannot be
        // represented.
        let res_precise = Word32Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kPreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsInvalid(&raw const res_precise)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        838,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_precise.IsInvalid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        // In OverApproximate mode, the returned type must contain all points in
        // both lhs and rhs, including the middle intersection point 2438280307u.
        let res_over = Word32Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kOverApproximate,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsWord32(&raw const res_over)),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        844,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(Type::AsWord32(
                    &raw const res_over,
                ))),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        845,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(&raw const lhs, 2438280307)),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, string);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        846,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.Contains(2438280307u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(&raw const rhs, 2438280307)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, string);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        847,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.Contains(2438280307u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_over),
                    2438280307,
                )),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, string);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        848,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(2438280307u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_over),
                    0,
                )),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, string);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        849,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(0u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_over),
                    u32::MAX,
                )),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, string);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        850,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(4294967295u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        // In GreatestLowerBound mode, returns the wrapping candidate
        // [max, min(lhs_to, rhs_to)] = [4294967295, 829474146].
        let res_glb = Word32Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kGreatestLowerBound,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsWord32(&raw const res_glb)),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, string);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        856,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(Type::AsWord32(
                    &raw const res_glb,
                ))),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, string);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        857,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_glb),
                    0,
                )),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, string);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        858,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(0u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_glb),
                    u32::MAX,
                )),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, string);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        859,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(4294967295u)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res_glb),
                    2438280307,
                )),
                expected_result: false,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_104, string);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        860,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(2438280307u)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_104.live()
                        }),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        // Case 3: Small wrapping range intersection that normalizes to a Set:
        // lhs: |                               |---|
        //   lhs_to (0)                 lhs_from (max - 10)
        //
        // rhs: |-------|                           |
        //           rhs_to (100)         rhs_from (max)
        //
        // res: |                                   |
        //   res_to (0)                   res_from (max)
        // -> {0, max} (normalized to Set)
        let lhs = Word32Type::Range(
            max32.wrapping_sub(10),
            0,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::Range(
            max32,
            100,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const lhs)),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, string);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        876,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_wrapping(&raw const rhs)),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_112, string);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        877,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_112.live()
                        }),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        let res = Word32Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kPreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsWord32(&raw const res)),
                expected_result: true,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, string);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        881,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::is_set(Type::AsWord32(&raw const res))),
                expected_result: true,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, string);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        882,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().is_set()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_120.live()
                        }),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"res.AsWord32().set_size()".as_ptr(),
                c"2".as_ptr(),
                &Word32Type::set_size(Type::AsWord32(&raw const res)),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                        883,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(Type::AsWord32(&raw const res), 0)),
                expected_result: true,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_127, string);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        884,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_127.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_127.live()
                        }),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res),
                    max32,
                )),
                expected_result: true,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_128, Message);
                    rt::temp!(t_131, string);
                    rt::temp!(t_130, AssertHelper);
                    Message::ctor(t_128.p());
                    let a_129 = t_128.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_130.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        885,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_131.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(Type::AsWord32(&raw const res), 1)),
                expected_result: false,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_132, Message);
                    rt::temp!(t_135, string);
                    rt::temp!(t_134, AssertHelper);
                    Message::ctor(t_132.p());
                    let a_133 = t_132.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_134.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        886,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_135.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_135.live()
                        }),
                    );
                    AssertHelper::op_assign(t_134.live(), a_133);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word32Type::Contains(
                    Type::AsWord32(&raw const res),
                    max32.wrapping_sub(1),
                )),
                expected_result: false,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_139, string);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        887,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_139.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_139.live()
                        }),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
        // 4. Same test with Word64Type
        let max64: usize = usize::MAX;
        let lhs = Word64Type::Range(
            max64.wrapping_sub(10),
            0,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word64Type::Range(
            max64,
            100,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::is_wrapping(&raw const lhs)),
                expected_result: true,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_140, Message);
                    rt::temp!(t_143, string);
                    rt::temp!(t_142, AssertHelper);
                    Message::ctor(t_140.p());
                    let a_141 = t_140.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_142.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        895,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_143.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_143.live()
                        }),
                    );
                    AssertHelper::op_assign(t_142.live(), a_141);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::is_wrapping(&raw const rhs)),
                expected_result: true,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_144, Message);
                    rt::temp!(t_147, string);
                    rt::temp!(t_146, AssertHelper);
                    Message::ctor(t_144.p());
                    let a_145 = t_144.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_146.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        896,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_147.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_147.live()
                        }),
                    );
                    AssertHelper::op_assign(t_146.live(), a_145);
                }
            }
        }
        let res = Word64Type::Intersect(
            &raw const lhs,
            &raw const rhs,
            type_resolution_mode::kPreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Type::IsWord64(&raw const res)),
                expected_result: true,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_151, string);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_150.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        900,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_151.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_151.live()
                        }),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::is_set(Type::AsWord64(&raw const res))),
                expected_result: true,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_152, Message);
                    rt::temp!(t_155, string);
                    rt::temp!(t_154, AssertHelper);
                    Message::ctor(t_152.p());
                    let a_153 = t_152.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_154.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        901,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_155.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().is_set()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_155.live()
                        }),
                    );
                    AssertHelper::op_assign(t_154.live(), a_153);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"res.AsWord64().set_size()".as_ptr(),
                c"2".as_ptr(),
                &Word64Type::set_size(Type::AsWord64(&raw const res)),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_156, Message);
                    rt::temp!(t_158, AssertHelper);
                    Message::ctor(t_156.p());
                    let a_157 = t_156.live() as *const Message;
                    AssertHelper::ctor(
                        t_158.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_158.live(), a_157);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::Contains(Type::AsWord64(&raw const res), 0)),
                expected_result: true,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_159, Message);
                    rt::temp!(t_162, string);
                    rt::temp!(t_161, AssertHelper);
                    Message::ctor(t_159.p());
                    let a_160 = t_159.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_161.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        903,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_162.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_162.live()
                        }),
                    );
                    AssertHelper::op_assign(t_161.live(), a_160);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Word64Type::Contains(
                    Type::AsWord64(&raw const res),
                    max64,
                )),
                expected_result: true,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_163, Message);
                    rt::temp!(t_166, string);
                    rt::temp!(t_165, AssertHelper);
                    Message::ctor(t_163.p());
                    let a_164 = t_163.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_165.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            __size_: 69,
                        },
                        904,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_166.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().Contains(max64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_166.live()
                        }),
                    );
                    AssertHelper::op_assign(t_165.live(), a_164);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftTypesTest::ctor(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftTypesTest_WordIntersectWrappingRanges_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftTypesTest_WordIntersectWrappingRanges_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftTypesTest_WordIntersectWrappingRanges_Test_test_info_() {
    *TurboshaftTypesTest_WordIntersectWrappingRanges_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb8a);
        string::ctor_0(t_1.p(), c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WordIntersectWrappingRanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    785,
                );
                t_2.live()
            },
            GetTypeId_TurboshaftTypesTest(),
            SuiteApiResolver_TurboshaftTypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                785,
            ),
            SuiteApiResolver_TurboshaftTypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                785,
            ),
            unique_ptr_fb8a::release({
                *t_4.p() = make_unique_3186();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTest_WordIntersectWrappingRanges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TurboshaftTypesTest::dtor(this as *mut TurboshaftTypesTest); }
}
