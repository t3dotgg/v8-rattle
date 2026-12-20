// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vector-unittest.cc

use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::array::array_i32_3;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::vector::{
    OneByteVector, StaticOneByteVector_6, VectorOf_const_i8, Vector_const_i32, Vector_const_i8, Vector_i32,
};
use crate::src::copies::lib::span::{span_const_i32, span_i32};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ad17_dad17, make_unique_4e95, make_unique_57d4, make_unique_9a6b, make_unique_b1cd,
    make_unique_b4a9, make_unique_db1f, unique_ptr_46b1, unique_ptr_672d, unique_ptr_8a2a, unique_ptr_c266,
    unique_ptr_e6c3,
};
use crate::test_::unittests::copies::lib::span::span_i32_3;
use crate::test_::unittests::copies::src::base::vector::{
    ArrayVector_const_i8_4, ArrayVector_const_i8_5, ArrayVector_i32_3, ArrayVector_i8_3,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher_i32, ElementsAreArray_i32_3, ElementsAre_i32_i32, ElementsAre_i32_i32_i32,
    MakePredicateFormatterFromMatcher_1d67, MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_i32,
    MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32,
    PredicateFormatterFromMatcher_ElementsAreArrayMatcher_i32,
    PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32, PredicateFormatterFromMatcher_fe48,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_const_i8_ptr_const_i8_ptr, CmpHelperNE_i8_ptr_i8_ptr,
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
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_Factories_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_Factories_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_Factories_Test),
    pub delete: unsafe fn(*mut VectorTest_Factories_Test),
    pub SetUp: unsafe fn(*mut VectorTest_Factories_Test),
    pub TearDown: unsafe fn(*mut VectorTest_Factories_Test),
    pub TestBody: unsafe fn(*mut VectorTest_Factories_Test),
    pub Setup: unsafe fn(*mut VectorTest_Factories_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_Factories_Test_VTABLE: rt::Const<(rt::VTable<VectorTest_Factories_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTest_Factories_Test_vtable {
            destroy: VectorTest_Factories_Test::dtor,
            delete: |p0| unsafe {
                VectorTest_Factories_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VectorTest_Factories_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VectorTest_Factories_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut vec = OneByteVector(c"foo".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"3u".as_ptr(), c"vec.size()".as_ptr(), &3, &vec.size());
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        16,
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
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\", 3)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, c"foo".as_ptr() as *const rt::c_void, 3usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let char_vec = ArrayVector_const_i8_4(c"foo".as_ptr() as *const [i8; 4]);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"char_vec.size()".as_ptr(),
                &4,
                &char_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memcmp(char_vec.begin(), \"foo\\0\", 4)".as_ptr(),
                &0,
                &rt::memcmp(char_vec.begin() as *const rt::c_void, b"foo\0\0".as_ptr() as *const rt::c_void, 4usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        vec = OneByteVector(b"foo\0\0\0".as_ptr() as *const i8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"3u".as_ptr(), c"vec.size()".as_ptr(), &3, &vec.size());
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\", 3)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, c"foo".as_ptr() as *const rt::c_void, 3usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        vec = OneByteVector(rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"vec.size()".as_ptr(), &0, &vec.size());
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        vec = OneByteVector(b"\0\0".as_ptr() as *const i8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"vec.size()".as_ptr(), &0, &vec.size());
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        vec = StaticOneByteVector_6(b"foo\0\0\0".as_ptr() as *const [i8; 6]);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"5u".as_ptr(), c"vec.size()".as_ptr(), &5, &vec.size());
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\\0\\0\", 5)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, b"foo\0\0\0".as_ptr() as *const rt::c_void, 5usize),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VectorTest_Factories_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_Factories_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_Factories_Test_test_info_() {
    *VectorTest_Factories_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_672d);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Factories".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 14),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 14),
            unique_ptr_672d::release({
                *t_4.p() = make_unique_b1cd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_Factories_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_Equals_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_Equals_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_Equals_Test),
    pub delete: unsafe fn(*mut VectorTest_Equals_Test),
    pub SetUp: unsafe fn(*mut VectorTest_Equals_Test),
    pub TearDown: unsafe fn(*mut VectorTest_Equals_Test),
    pub TestBody: unsafe fn(*mut VectorTest_Equals_Test),
    pub Setup: unsafe fn(*mut VectorTest_Equals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_Equals_Test_VTABLE: rt::Const<(rt::VTable<VectorTest_Equals_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTest_Equals_Test_vtable {
            destroy: VectorTest_Equals_Test::dtor,
            delete: |p0| unsafe {
                VectorTest_Equals_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VectorTest_Equals_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VectorTest_Equals_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let foo1 = VectorOf_const_i8(c"foo".as_ptr(), 3);
        let mut foo2: Vector_const_i8 = ArrayVector_const_i8_5(c"ffoo".as_ptr() as *const [i8; 5]).op_add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"4u".as_ptr(), c"foo2.size()".as_ptr(), &4, &foo2.size());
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Vector_const_i8::Truncate(&raw mut foo2, foo2.size().wrapping_sub(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_i8_ptr_const_i8_ptr(
                &raw mut gtest_ar,
                c"foo1.begin()".as_ptr(),
                c"foo2.begin()".as_ptr(),
                &foo1.begin(),
                &foo2.begin(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i8_Vector_const_i8(
                &raw mut gtest_ar,
                c"foo1".as_ptr(),
                c"foo2".as_ptr(),
                &raw const foo1,
                &raw const foo2,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Compare base::Vector<char> against base::Vector<const char>.
        let mut arr1: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr2: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr3: [i8; 3] = [b'a' as i8, b'b' as i8, b'd' as i8];
        let vec1_char = ArrayVector_i8_3(&raw mut arr1);
        let vec1_const_char: Vector_const_i8 = vec1_char.to_Vector_const_i8_i8();
        let vec2_char = ArrayVector_i8_3(&raw mut arr2);
        let vec3_char = ArrayVector_i8_3(&raw mut arr3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"vec1_char.begin()".as_ptr(),
                c"vec2_char.begin()".as_ptr(),
                &vec1_char.begin(),
                &vec2_char.begin(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vec1_char.op_eq_i8(vec1_const_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        59,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_char == vec1_const_char".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(vec1_char.op_eq(vec2_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_char == vec2_char".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(vec2_char.op_eq_i8(vec1_const_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        61,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_const_char == vec2_char".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!vec3_char.op_eq_i8(vec1_const_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_const_char != vec3_char".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!vec3_char.op_eq(vec2_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        63,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec3_char != vec2_char".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(!vec3_char.op_eq_i8(vec1_const_char)),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        64,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec3_char != vec1_const_char".as_ptr(),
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
        (*this).base.vptr = &raw const VectorTest_Equals_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_Equals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_Equals_Test_test_info_() {
    *VectorTest_Equals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46b1);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 39),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 39),
            unique_ptr_46b1::release({
                *t_4.p() = make_unique_57d4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_Equals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_ConstexprFactories_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_ConstexprFactories_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_ConstexprFactories_Test),
    pub delete: unsafe fn(*mut VectorTest_ConstexprFactories_Test),
    pub SetUp: unsafe fn(*mut VectorTest_ConstexprFactories_Test),
    pub TearDown: unsafe fn(*mut VectorTest_ConstexprFactories_Test),
    pub TestBody: unsafe fn(*mut VectorTest_ConstexprFactories_Test),
    pub Setup: unsafe fn(*mut VectorTest_ConstexprFactories_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_ConstexprFactories_Test_VTABLE: rt::Const<(
    rt::VTable<VectorTest_ConstexprFactories_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VectorTest_ConstexprFactories_Test_vtable {
        destroy: VectorTest_ConstexprFactories_Test::dtor,
        delete: |p0| unsafe {
            VectorTest_ConstexprFactories_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VectorTest_ConstexprFactories_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VectorTest_ConstexprFactories_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, ElementsAreArrayMatcher_i32);
                rt::temp!(t_1, PredicateFormatterFromMatcher_ElementsAreArrayMatcher_i32);
                MakePredicateFormatterFromMatcher_ElementsAreArrayMatcher_i32(t_1.p(), {
                    ElementsAreArray_i32_3(t_2.p(), VectorTest_ConstexprFactories_Test_TestBody_kInit1.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher_ElementsAreArrayMatcher_i32::call_Vector_const_i32(
                    &raw mut gtest_ar,
                    t_1.live(),
                    c"kVec1".as_ptr(),
                    VectorTest_ConstexprFactories_Test_TestBody_kVec1.p(),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_Vector_const_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(4, 11)),
                c"kVec2".as_ptr(),
                VectorTest_ConstexprFactories_Test_TestBody_kVec2.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VectorTest_ConstexprFactories_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_ConstexprFactories_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_ConstexprFactories_Test_test_info_() {
    *VectorTest_ConstexprFactories_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c266);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstexprFactories".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 68),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 68),
            unique_ptr_c266::release({
                *t_4.p() = make_unique_9a6b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_ConstexprFactories_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static VectorTest_ConstexprFactories_Test_TestBody_kInit1: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

pub static VectorTest_ConstexprFactories_Test_TestBody_kVec1: rt::Const<Vector_const_i32> =
    rt::Const::new(Vector_const_i32 {
        span_: span_const_i32 {
            __data_: VectorTest_ConstexprFactories_Test_TestBody_kInit1.p() as *const i32,
            __size_: 3,
        },
    });

pub static VectorTest_ConstexprFactories_Test_TestBody_kVec2: rt::Const<Vector_const_i32> =
    rt::Const::new(Vector_const_i32 {
        span_: span_const_i32 {
            __data_: VectorTest_ConstexprFactories_Test_TestBody_kInit1.p() as *const i32,
            __size_: 2,
        },
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_SpanConversion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_SpanConversion_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_SpanConversion_Test),
    pub delete: unsafe fn(*mut VectorTest_SpanConversion_Test),
    pub SetUp: unsafe fn(*mut VectorTest_SpanConversion_Test),
    pub TearDown: unsafe fn(*mut VectorTest_SpanConversion_Test),
    pub TestBody: unsafe fn(*mut VectorTest_SpanConversion_Test),
    pub Setup: unsafe fn(*mut VectorTest_SpanConversion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_SpanConversion_Test_VTABLE: rt::Const<(rt::VTable<VectorTest_SpanConversion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTest_SpanConversion_Test_vtable {
            destroy: VectorTest_SpanConversion_Test::dtor,
            delete: |p0| unsafe {
                VectorTest_SpanConversion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VectorTest_SpanConversion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VectorTest_SpanConversion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr: [i32; 3] = [1, 2, 3];
        let static_span = span_i32_3::new(&raw mut arr);
        let dynamic_span = span_i32::new_3(&raw mut arr);
        let vec_from_static = Vector_i32::new_i32_3(static_span);
        let vec_from_dynamic = Vector_i32::new_i32_18446744073709551615(dynamic_span);
        let const_vec_from_mutable_span = Vector_const_i32::new_i32_18446744073709551615(dynamic_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_i32_Vector_i32(
                &raw mut gtest_ar,
                c"vec_from_static".as_ptr(),
                c"vec_from_dynamic".as_ptr(),
                &raw const vec_from_static,
                &raw const vec_from_dynamic,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_i32_Vector_const_i32(
                &raw mut gtest_ar,
                c"vec_from_dynamic".as_ptr(),
                c"const_vec_from_mutable_span".as_ptr(),
                &raw const vec_from_dynamic,
                &raw const const_vec_from_mutable_span,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let span_from_vec = span_i32::__Cr_new_Vector_i32_ref_Vector_i32_ref_465_0f627(vec_from_dynamic);
        let const_span_from_vec = span_const_i32::new_Vector_i32_ref(vec_from_dynamic);
        let explicit_span_from_vec = span_i32::__Cr_new_Vector_i32_ref_Vector_i32_ref_465_0f627(vec_from_dynamic);
        let explicit_const_span_from_vec = span_const_i32::new_Vector_i32_ref(vec_from_dynamic);
        let s = span_i32::__Cr_new_Vector_i32_ref_Vector_i32_ref_465_0f627(vec_from_dynamic);
        let const_vec_of_mutable = Vector_i32::new_i32_18446744073709551615(dynamic_span);
        let span_from_const_vec = span_i32::__Cr_new_Vector_i32_ref_Vector_i32_ref_465_5ed63(const_vec_of_mutable);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &span_from_vec.size(),
                &3,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"const_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &const_span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"const_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_span_from_vec.size(),
                &3,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"explicit_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &explicit_span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"explicit_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &explicit_span_from_vec.size(),
                &3,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"explicit_const_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &explicit_const_span_from_vec.data(),
                &raw const arr,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"explicit_const_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &explicit_const_span_from_vec.size(),
                &3,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"s.data()".as_ptr(),
                c"arr".as_ptr(),
                &s.data(),
                &raw const arr,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(&raw mut gtest_ar, c"s.size()".as_ptr(), c"3u".as_ptr(), &s.size(), &3);
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ptr_i32_array(
                &raw mut gtest_ar,
                c"span_from_const_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &span_from_const_vec.data(),
                &raw const arr,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"span_from_const_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &span_from_const_vec.size(),
                &3,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VectorTest_SpanConversion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_SpanConversion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_SpanConversion_Test_test_info_() {
    *VectorTest_SpanConversion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a2a);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpanConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 79),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 79),
            unique_ptr_8a2a::release({
                *t_4.p() = make_unique_db1f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_SpanConversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_SpanCompatibleMethods_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_SpanCompatibleMethods_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test),
    pub delete: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test),
    pub SetUp: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test),
    pub TearDown: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test),
    pub TestBody: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test),
    pub Setup: unsafe fn(*mut VectorTest_SpanCompatibleMethods_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_SpanCompatibleMethods_Test_VTABLE: rt::Const<(
    rt::VTable<VectorTest_SpanCompatibleMethods_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VectorTest_SpanCompatibleMethods_Test_vtable {
        destroy: VectorTest_SpanCompatibleMethods_Test::dtor,
        delete: |p0| unsafe {
            VectorTest_SpanCompatibleMethods_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VectorTest_SpanCompatibleMethods_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VectorTest_SpanCompatibleMethods_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_Vector_const_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(10, 20)),
                c"kFirst2".as_ptr(),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kFirst2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i32_5de5(
                &raw mut gtest_ar,
                c"kVec.first(5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).first(5),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).first(0).empty(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        127,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.first(0).empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32::call_Vector_const_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32_i32(ElementsAre_i32_i32(40, 50)),
                c"kLast2".as_ptr(),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kLast2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i32_5de5(
                &raw mut gtest_ar,
                c"kVec.last(5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).last(5),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).last(0).empty(),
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.last(0).empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_fe48::call_Vector_const_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(30, 40, 50)),
                c"kSubFrom2".as_ptr(),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kSubFrom2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i32_5de5(
                &raw mut gtest_ar,
                c"kVec.subspan(0)".as_ptr(),
                c"kVec".as_ptr(),
                &(*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).subspan(0, dynamic_extent),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).subspan(5, dynamic_extent).empty(),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        143,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(5).empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_fe48::call_Vector_const_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(20, 30, 40)),
                c"kSubMiddle".as_ptr(),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kSubMiddle.p(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i32_5de5(
                &raw mut gtest_ar,
                c"kVec.subspan(0, 5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).subspan(0, 5),
                VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).subspan(2, 0).empty(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        151,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(2, 0).empty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(
                    (*VectorTest_SpanCompatibleMethods_Test_TestBody_kVec.p()).subspan(5, 0).empty(),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        152,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(5, 0).empty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Vector_i32::new().subspan(0, 0).empty()),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                        string_view { __data_: c"../../test/unittests/base/vector-unittest.cc".as_ptr(), __size_: 44 },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::Vector<int>{}.subspan(0, 0).empty()".as_ptr(),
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
        let mut mutable_arr: [i32; 3] = [1, 2, 3];
        let mutable_vec = ArrayVector_i32_3(&raw mut mutable_arr);
        *mutable_vec.front() = 100;
        *mutable_vec.back() = 300;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_fe48::call_Vector_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(100, 2, 300)),
                c"mutable_vec".as_ptr(),
                &raw const mutable_vec,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        let const_mutable_vec = mutable_vec;
        *const_mutable_vec.front() = 10;
        *const_mutable_vec.back() = 30;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_fe48::call_Vector_i32(
                &raw mut gtest_ar,
                &MakePredicateFormatterFromMatcher_1d67(ElementsAre_i32_i32_i32(10, 2, 30)),
                c"mutable_vec".as_ptr(),
                &raw const mutable_vec,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VectorTest_SpanCompatibleMethods_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_SpanCompatibleMethods_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_SpanCompatibleMethods_Test_test_info_() {
    *VectorTest_SpanCompatibleMethods_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6c3);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpanCompatibleMethods".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 114),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_e6c3::release({
                *t_4.p() = make_unique_b4a9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_SpanCompatibleMethods_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kArr: rt::Const<[i32; 5]> =
    rt::Const::new([10, 20, 30, 40, 50]);

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kVec: rt::Const<Vector_const_i32> =
    rt::Const::new(Vector_const_i32 {
        span_: span_const_i32 {
            __data_: VectorTest_SpanCompatibleMethods_Test_TestBody_kArr.p() as *const i32,
            __size_: 5,
        },
    });

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kFirst2: rt::Const<Vector_const_i32> =
    rt::Const::new(Vector_const_i32 {
        span_: span_const_i32 {
            __data_: VectorTest_SpanCompatibleMethods_Test_TestBody_kArr.p() as *const i32,
            __size_: 2,
        },
    });

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kLast2: rt::Const<Vector_const_i32> =
    rt::Const::new(unsafe {
        Vector_const_i32 {
            span_: span_const_i32 {
                __data_: (VectorTest_SpanCompatibleMethods_Test_TestBody_kArr.p() as *const i32).add(3),
                __size_: 2,
            },
        }
    });

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kSubFrom2: rt::Const<Vector_const_i32> =
    rt::Const::new(unsafe {
        Vector_const_i32 {
            span_: span_const_i32 {
                __data_: (VectorTest_SpanCompatibleMethods_Test_TestBody_kArr.p() as *const i32).add(2),
                __size_: 3,
            },
        }
    });

pub static VectorTest_SpanCompatibleMethods_Test_TestBody_kSubMiddle: rt::Const<Vector_const_i32> =
    rt::Const::new(unsafe {
        Vector_const_i32 {
            span_: span_const_i32 {
                __data_: (VectorTest_SpanCompatibleMethods_Test_TestBody_kArr.p() as *const i32).add(1),
                __size_: 3,
            },
        }
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_ArrayConversion_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTest_ArrayConversion_Test_vtable {
    pub destroy: unsafe fn(*mut VectorTest_ArrayConversion_Test),
    pub delete: unsafe fn(*mut VectorTest_ArrayConversion_Test),
    pub SetUp: unsafe fn(*mut VectorTest_ArrayConversion_Test),
    pub TearDown: unsafe fn(*mut VectorTest_ArrayConversion_Test),
    pub TestBody: unsafe fn(*mut VectorTest_ArrayConversion_Test),
    pub Setup: unsafe fn(*mut VectorTest_ArrayConversion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VectorTest_ArrayConversion_Test_VTABLE: rt::Const<(rt::VTable<VectorTest_ArrayConversion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTest_ArrayConversion_Test_vtable {
            destroy: VectorTest_ArrayConversion_Test::dtor,
            delete: |p0| unsafe {
                VectorTest_ArrayConversion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VectorTest_ArrayConversion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VectorTest_ArrayConversion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut arr = array_i32_3 { __elems_: [1, 2, 3] };
        let vec_from_arr = Vector_i32::new_i32_3_array_i32_3_ref(&raw mut arr);
        let const_vec_from_arr = Vector_const_i32::new_i32_3(&raw mut arr);
        let const_vec_from_const_arr =
            Vector_const_i32::new_i32_3_69(VectorTest_ArrayConversion_Test_TestBody_const_arr.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ptr_i32_ptr(
                &raw mut gtest_ar,
                c"vec_from_arr.data()".as_ptr(),
                c"arr.data()".as_ptr(),
                &vec_from_arr.data(),
                &array_i32_3::data(&raw mut arr),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"vec_from_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &vec_from_arr.size(),
                &3,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i32_ptr_i32_ptr(
                &raw mut gtest_ar,
                c"const_vec_from_arr.data()".as_ptr(),
                c"arr.data()".as_ptr(),
                &const_vec_from_arr.data(),
                &array_i32_3::data(&raw mut arr),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"const_vec_from_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_vec_from_arr.size(),
                &3,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_i32_ptr_const_i32_ptr(
                &raw mut gtest_ar,
                c"const_vec_from_const_arr.data()".as_ptr(),
                c"const_arr.data()".as_ptr(),
                &const_vec_from_const_arr.data(),
                &array_i32_3::data_const(VectorTest_ArrayConversion_Test_TestBody_const_arr.p()),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"const_vec_from_const_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_vec_from_const_arr.size(),
                &3,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_i32_Vector_const_i32(
                &raw mut gtest_ar,
                c"vec_from_arr".as_ptr(),
                c"const_vec_from_arr".as_ptr(),
                &raw const vec_from_arr,
                &raw const const_vec_from_arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Vector_const_i32_5de5(
                &raw mut gtest_ar,
                c"const_vec_from_arr".as_ptr(),
                c"const_vec_from_const_arr".as_ptr(),
                &raw const const_vec_from_arr,
                &raw const const_vec_from_const_arr,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VectorTest_ArrayConversion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VectorTest_ArrayConversion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VectorTest_ArrayConversion_Test_test_info_() {
    *VectorTest_ArrayConversion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ad17_dad17);
        string::ctor_0(t_1.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ArrayConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/vector-unittest.cc".as_ptr(), 167),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                167,
            ),
            __Cr_unique_ptr_ad17_dad17::release({
                *t_4.p() = make_unique_4e95();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTest_ArrayConversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static VectorTest_ArrayConversion_Test_TestBody_const_arr: rt::Const<array_i32_3> =
    rt::Const::new(array_i32_3 { __elems_: [1, 2, 3] });
