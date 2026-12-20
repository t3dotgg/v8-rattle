// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::hashing::{
    Hasher, bit_equal_to_f32, bit_equal_to_f64, bit_equal_to_i16, bit_equal_to_i32, bit_equal_to_i64, bit_equal_to_i8,
    bit_equal_to_isize, bit_equal_to_u16, bit_equal_to_u32, bit_equal_to_u64, bit_equal_to_u8, bit_equal_to_usize,
    bit_hash_f32, bit_hash_f64, bit_hash_i16, bit_hash_i32, bit_hash_i64, bit_hash_i8, bit_hash_isize, bit_hash_u16,
    bit_hash_u32, bit_hash_u64, bit_hash_u8, bit_hash_usize, hash_usize, hash_value_f32, hash_value_f64,
    hash_value_i16, hash_value_i32, hash_value_i64, hash_value_isize, hash_value_u16, hash_value_u32, hash_value_u64,
    hash_value_u8, hash_value_usize,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::hashing::{
    base_hash_i8_77ba9, hash_bool, hash_f64, hash_i32, hash_isize, hash_u16, hash_u32, hash_u8,
};
use crate::src::copies::lib::__functional::operations::{equal_to_i32, equal_to_isize, equal_to_u32};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_i32_50d3, __tree_const_iterator_u32_9018, __tree_const_iterator_usize_1501,
    op_ne___tree_const_iterator_i32_50d3_ref, op_ne___tree_const_iterator_u32_9018_ref,
    op_ne___tree_const_iterator_usize_1501_ref,
};
use crate::src::copies::lib::set::{set_i32, set_u32, set_usize};
use crate::src::copies::lib::span::{
    span_const_f32, span_const_f64, span_const_i32, span_const_u16, span_const_u32, span_const_u8, span_const_usize,
    span_i32, span_u16, span_u32, span_u8, span_usize,
};
use crate::src::flags::flags::v8_flags;
use crate::test_::unittests::copies::lib::__functional::operations::{
    equal_to_f32, equal_to_f64, equal_to_i16, equal_to_i64, equal_to_i8, equal_to_u16, equal_to_u64, equal_to_u8,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5835_d5835, make_unique_0fa9, make_unique_1958, make_unique_6326, make_unique_8509,
    make_unique_8767, make_unique_92cb, make_unique_e665, make_unique_f176, unique_ptr_21b2, unique_ptr_33ac,
    unique_ptr_3a4e, unique_ptr_7ca2, unique_ptr_9988, unique_ptr_b6f8, unique_ptr_c521,
};
use crate::test_::unittests::copies::lib::__tree::{
    __tree_const_iterator_f32_d918, __tree_const_iterator_f64_282d, __tree_const_iterator_i16_f842,
    __tree_const_iterator_i64_5b45, __tree_const_iterator_i8_db20, __tree_const_iterator_isize_503c,
    __tree_const_iterator_u16_46ca, __tree_const_iterator_u64_2eff, __tree_const_iterator_u8_7503,
    op_ne___tree_const_iterator_f32_d918_ref, op_ne___tree_const_iterator_f64_282d_ref,
    op_ne___tree_const_iterator_i16_f842_ref, op_ne___tree_const_iterator_i64_5b45_ref,
    op_ne___tree_const_iterator_i8_db20_ref, op_ne___tree_const_iterator_isize_503c_ref,
    op_ne___tree_const_iterator_u16_46ca_ref, op_ne___tree_const_iterator_u64_2eff_ref,
    op_ne___tree_const_iterator_u8_7503_ref,
};
use crate::test_::unittests::copies::lib::set::{
    set_f32, set_f64, set_i16, set_i64, set_i8, set_isize, set_u16, set_u64, set_u8,
};
use crate::test_::unittests::copies::lib::span::{
    span_const_Foo, span_const_f32_128, span_const_f64_128, span_const_i16, span_const_i16_128, span_const_i32_128,
    span_const_i64, span_const_i64_128, span_const_i8, span_const_i8_128, span_const_isize, span_const_isize_128,
    span_const_u16_128, span_const_u32_128, span_const_u64, span_const_u64_128, span_const_u8_128,
    span_const_usize_128, span_f32, span_f32_0, span_f32_128, span_f64, span_f64_0, span_f64_128, span_i16, span_i16_0,
    span_i16_128, span_i32_0, span_i32_128, span_i64, span_i64_0, span_i64_128, span_i8, span_i8_0, span_i8_128,
    span_isize, span_isize_0, span_isize_128, span_u16_0, span_u16_128, span_u32_0, span_u32_128, span_u64, span_u64_0,
    span_u64_128, span_u8_0, span_u8_128, span_usize_0, span_usize_128,
};
use crate::test_::unittests::copies::src::base::hashing::{
    hash_Foo, hash_combine_i32_f64, hash_f32, hash_i16, hash_i64, hash_range_Foo_ptr, hash_range_f32_ptr,
    hash_range_f64_ptr, hash_range_i16_ptr, hash_range_i32_ptr, hash_range_i64_ptr, hash_range_i8_ptr,
    hash_range_isize_ptr, hash_range_u16_ptr, hash_range_u32_ptr, hash_range_u64_ptr, hash_range_u8_ptr,
    hash_range_usize_ptr, hash_span_const_Foo, hash_span_const_f32, hash_span_const_f32_128, hash_span_const_f64,
    hash_span_const_f64_128, hash_span_const_i16, hash_span_const_i16_128, hash_span_const_i32,
    hash_span_const_i32_128, hash_span_const_i64, hash_span_const_i64_128, hash_span_const_i8, hash_span_const_i8_128,
    hash_span_const_isize, hash_span_const_isize_128, hash_span_const_u16, hash_span_const_u16_128,
    hash_span_const_u32, hash_span_const_u32_128, hash_span_const_u64, hash_span_const_u64_128, hash_span_const_u8,
    hash_span_const_u8_128, hash_span_const_usize, hash_span_const_usize_128, hash_span_f32, hash_span_f32_0,
    hash_span_f32_128, hash_span_f64, hash_span_f64_0, hash_span_f64_128, hash_span_i16, hash_span_i16_0,
    hash_span_i16_128, hash_span_i32, hash_span_i32_0, hash_span_i32_128, hash_span_i64, hash_span_i64_0,
    hash_span_i64_128, hash_span_i8, hash_span_i8_0, hash_span_i8_128, hash_span_isize, hash_span_isize_0,
    hash_span_isize_128, hash_span_u16, hash_span_u16_0, hash_span_u16_128, hash_span_u32, hash_span_u32_0,
    hash_span_u32_128, hash_span_u64, hash_span_u64_0, hash_span_u64_128, hash_span_u8, hash_span_u8_0,
    hash_span_u8_128, hash_span_usize, hash_span_usize_0, hash_span_usize_128, hash_u64,
    hash_value_const_Foo_18446744073709551615, hash_value_const_f32_128, hash_value_const_f32_18446744073709551615,
    hash_value_const_f64_128, hash_value_const_f64_18446744073709551615, hash_value_const_i16_128,
    hash_value_const_i16_18446744073709551615, hash_value_const_i32_128, hash_value_const_i32_18446744073709551615,
    hash_value_const_i64_128, hash_value_const_i64_18446744073709551615, hash_value_const_i8_128,
    hash_value_const_i8_18446744073709551615, hash_value_const_isize_128, hash_value_const_isize_18446744073709551615,
    hash_value_const_u16_128, hash_value_const_u16_18446744073709551615, hash_value_const_u32_128,
    hash_value_const_u32_18446744073709551615, hash_value_const_u64_128, hash_value_const_u64_18446744073709551615,
    hash_value_const_u8_128, hash_value_const_u8_18446744073709551615, hash_value_const_usize_128,
    hash_value_const_usize_18446744073709551615, hash_value_f32_0, hash_value_f32_128,
    hash_value_f32_128_f32_array_ref, hash_value_f32_18446744073709551615, hash_value_f64_0, hash_value_f64_128,
    hash_value_f64_128_f64_array_ref, hash_value_f64_18446744073709551615, hash_value_i16_0, hash_value_i16_128,
    hash_value_i16_128_i16_array_ref, hash_value_i16_18446744073709551615, hash_value_i32_0, hash_value_i32_128,
    hash_value_i32_128_i32_array_ref, hash_value_i32_18446744073709551615, hash_value_i64_0, hash_value_i64_128,
    hash_value_i64_128_i64_array_ref, hash_value_i64_18446744073709551615, hash_value_i8_0, hash_value_i8_128,
    hash_value_i8_128_i8_array_ref, hash_value_i8_18446744073709551615, hash_value_isize_0, hash_value_isize_128,
    hash_value_isize_128_isize_array_ref, hash_value_isize_18446744073709551615, hash_value_u16_0, hash_value_u16_128,
    hash_value_u16_128_u16_array_ref, hash_value_u16_18446744073709551615, hash_value_u32_0, hash_value_u32_128,
    hash_value_u32_128_u32_array_ref, hash_value_u32_18446744073709551615, hash_value_u64_0, hash_value_u64_128,
    hash_value_u64_128_u64_array_ref, hash_value_u64_18446744073709551615, hash_value_u8_0, hash_value_u8_128,
    hash_value_u8_128_u8_array_ref, hash_value_u8_18446744073709551615, hash_value_usize_0, hash_value_usize_128,
    hash_value_usize_128_usize_array_ref, hash_value_usize_18446744073709551615,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_usize_usize, internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GenerateNames_65fa, TypeParameterizedTest_HashingTest_065b, TypeParameterizedTest_HashingTest_1288,
    TypeParameterizedTest_HashingTest_20b3, TypeParameterizedTest_HashingTest_63f4,
    TypeParameterizedTest_HashingTest_6bb4, TypeParameterizedTest_HashingTest_9405,
    TypeParameterizedTest_HashingTest_bd55, TypeParameterizedTest_HashingTest_e722,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    AssertPred2Helper_bit_equal_to_f32_f32_f32, AssertPred2Helper_bit_equal_to_f64_f64_f64,
    AssertPred2Helper_bit_equal_to_i16_i16_i16, AssertPred2Helper_bit_equal_to_i32_i32_i32,
    AssertPred2Helper_bit_equal_to_i64_i64_i64, AssertPred2Helper_bit_equal_to_i8_i8_i8,
    AssertPred2Helper_bit_equal_to_isize_isize_isize, AssertPred2Helper_bit_equal_to_u16_u16_u16,
    AssertPred2Helper_bit_equal_to_u32_u32_u32, AssertPred2Helper_bit_equal_to_u64_u64_u64,
    AssertPred2Helper_bit_equal_to_u8_u8_u8, AssertPred2Helper_bit_equal_to_usize_usize_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashBool_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashBool_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashBool_Test),
    pub delete: unsafe fn(*mut HashingTest_HashBool_Test),
    pub SetUp: unsafe fn(*mut HashingTest_HashBool_Test),
    pub TearDown: unsafe fn(*mut HashingTest_HashBool_Test),
    pub TestBody: unsafe fn(*mut HashingTest_HashBool_Test),
    pub Setup: unsafe fn(*mut HashingTest_HashBool_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashBool_Test_VTABLE: rt::Const<(rt::VTable<HashingTest_HashBool_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashBool_Test_vtable {
            destroy: HashingTest_HashBool_Test::dtor,
            delete: |p0| unsafe {
                HashingTest_HashBool_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashBool_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashBool_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_HashBool_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_bool);
        let h1 = rt::room!(hash_bool);
        let h2 = rt::room!(hash_bool);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h1(true)".as_ptr(),
                c"h2(true)".as_ptr(),
                &h1.call(true),
                &h2.call(true),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h1(false)".as_ptr(),
                c"h2(false)".as_ptr(),
                &h1.call(false),
                &h2.call(false),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"h(true)".as_ptr(),
                c"h(false)".as_ptr(),
                &h.call(true),
                &h.call(false),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static HashingTest_HashBool_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_HashBool_Test_test_info_() {
    *HashingTest_HashBool_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ca2);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashBool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 16),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_7ca2::release({
                *t_4.p() = make_unique_0fa9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_HashBool_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashFloatZero_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashFloatZero_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashFloatZero_Test),
    pub delete: unsafe fn(*mut HashingTest_HashFloatZero_Test),
    pub SetUp: unsafe fn(*mut HashingTest_HashFloatZero_Test),
    pub TearDown: unsafe fn(*mut HashingTest_HashFloatZero_Test),
    pub TestBody: unsafe fn(*mut HashingTest_HashFloatZero_Test),
    pub Setup: unsafe fn(*mut HashingTest_HashFloatZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashFloatZero_Test_VTABLE: rt::Const<(rt::VTable<HashingTest_HashFloatZero_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashFloatZero_Test_vtable {
            destroy: HashingTest_HashFloatZero_Test::dtor,
            delete: |p0| unsafe {
                HashingTest_HashFloatZero_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashFloatZero_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashFloatZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_HashFloatZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_f32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h(0.0f)".as_ptr(),
                c"h(-0.0f)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HashingTest_HashFloatZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_HashFloatZero_Test_test_info_() {
    *HashingTest_HashFloatZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33ac);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashFloatZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 23),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_33ac::release({
                *t_4.p() = make_unique_6326();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_HashFloatZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashDoubleZero_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashDoubleZero_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashDoubleZero_Test),
    pub delete: unsafe fn(*mut HashingTest_HashDoubleZero_Test),
    pub SetUp: unsafe fn(*mut HashingTest_HashDoubleZero_Test),
    pub TearDown: unsafe fn(*mut HashingTest_HashDoubleZero_Test),
    pub TestBody: unsafe fn(*mut HashingTest_HashDoubleZero_Test),
    pub Setup: unsafe fn(*mut HashingTest_HashDoubleZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashDoubleZero_Test_VTABLE: rt::Const<(rt::VTable<HashingTest_HashDoubleZero_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashDoubleZero_Test_vtable {
            destroy: HashingTest_HashDoubleZero_Test::dtor,
            delete: |p0| unsafe {
                HashingTest_HashDoubleZero_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashDoubleZero_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashDoubleZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_HashDoubleZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_f64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h(0.0)".as_ptr(),
                c"h(-0.0)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HashingTest_HashDoubleZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_HashDoubleZero_Test_test_info_() {
    *HashingTest_HashDoubleZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c521);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashDoubleZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 28),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            unique_ptr_c521::release({
                *t_4.p() = make_unique_e665();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_HashDoubleZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[inline]
pub unsafe fn GetRandomSeedFromFlag(random_seed: i32) -> isize {
    if random_seed != 0 { random_seed as isize } else { TimeTicks::Now().base.ToInternalValue() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_f64 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_f64),
    pub delete: unsafe fn(*mut HashingTest_f64),
    pub SetUp: unsafe fn(*mut HashingTest_f64),
    pub TearDown: unsafe fn(*mut HashingTest_f64),
    pub TestBody: unsafe fn(*mut HashingTest_f64),
    pub Setup: unsafe fn(*mut HashingTest_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_f64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_f64_vtable {
        destroy: HashingTest_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_f32 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_f32),
    pub delete: unsafe fn(*mut HashingTest_f32),
    pub SetUp: unsafe fn(*mut HashingTest_f32),
    pub TearDown: unsafe fn(*mut HashingTest_f32),
    pub TestBody: unsafe fn(*mut HashingTest_f32),
    pub Setup: unsafe fn(*mut HashingTest_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_f32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_f32_vtable {
        destroy: HashingTest_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i32 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_i32),
    pub delete: unsafe fn(*mut HashingTest_i32),
    pub SetUp: unsafe fn(*mut HashingTest_i32),
    pub TearDown: unsafe fn(*mut HashingTest_i32),
    pub TestBody: unsafe fn(*mut HashingTest_i32),
    pub Setup: unsafe fn(*mut HashingTest_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_i32_vtable {
        destroy: HashingTest_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i64 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_i64),
    pub delete: unsafe fn(*mut HashingTest_i64),
    pub SetUp: unsafe fn(*mut HashingTest_i64),
    pub TearDown: unsafe fn(*mut HashingTest_i64),
    pub TestBody: unsafe fn(*mut HashingTest_i64),
    pub Setup: unsafe fn(*mut HashingTest_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_i64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_i64_vtable {
        destroy: HashingTest_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_isize {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_isize),
    pub delete: unsafe fn(*mut HashingTest_isize),
    pub SetUp: unsafe fn(*mut HashingTest_isize),
    pub TearDown: unsafe fn(*mut HashingTest_isize),
    pub TestBody: unsafe fn(*mut HashingTest_isize),
    pub Setup: unsafe fn(*mut HashingTest_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_isize_VTABLE: rt::Const<(rt::VTable<HashingTest_isize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_isize_vtable {
            destroy: HashingTest_isize::dtor,
            delete: |p0| unsafe {
                HashingTest_isize::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i16 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_i16),
    pub delete: unsafe fn(*mut HashingTest_i16),
    pub SetUp: unsafe fn(*mut HashingTest_i16),
    pub TearDown: unsafe fn(*mut HashingTest_i16),
    pub TestBody: unsafe fn(*mut HashingTest_i16),
    pub Setup: unsafe fn(*mut HashingTest_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_i16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_i16_vtable {
        destroy: HashingTest_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i8 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_i8),
    pub delete: unsafe fn(*mut HashingTest_i8),
    pub SetUp: unsafe fn(*mut HashingTest_i8),
    pub TearDown: unsafe fn(*mut HashingTest_i8),
    pub TestBody: unsafe fn(*mut HashingTest_i8),
    pub Setup: unsafe fn(*mut HashingTest_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_i8_vtable {
        destroy: HashingTest_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u8 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_u8),
    pub delete: unsafe fn(*mut HashingTest_u8),
    pub SetUp: unsafe fn(*mut HashingTest_u8),
    pub TearDown: unsafe fn(*mut HashingTest_u8),
    pub TestBody: unsafe fn(*mut HashingTest_u8),
    pub Setup: unsafe fn(*mut HashingTest_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_u8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_u8_vtable {
        destroy: HashingTest_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u32 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_u32),
    pub delete: unsafe fn(*mut HashingTest_u32),
    pub SetUp: unsafe fn(*mut HashingTest_u32),
    pub TearDown: unsafe fn(*mut HashingTest_u32),
    pub TestBody: unsafe fn(*mut HashingTest_u32),
    pub Setup: unsafe fn(*mut HashingTest_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_u32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_u32_vtable {
        destroy: HashingTest_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u64 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_u64),
    pub delete: unsafe fn(*mut HashingTest_u64),
    pub SetUp: unsafe fn(*mut HashingTest_u64),
    pub TearDown: unsafe fn(*mut HashingTest_u64),
    pub TestBody: unsafe fn(*mut HashingTest_u64),
    pub Setup: unsafe fn(*mut HashingTest_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_u64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_u64_vtable {
        destroy: HashingTest_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_usize {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_usize),
    pub delete: unsafe fn(*mut HashingTest_usize),
    pub SetUp: unsafe fn(*mut HashingTest_usize),
    pub TearDown: unsafe fn(*mut HashingTest_usize),
    pub TestBody: unsafe fn(*mut HashingTest_usize),
    pub Setup: unsafe fn(*mut HashingTest_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_usize_VTABLE: rt::Const<(rt::VTable<HashingTest_usize_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_usize_vtable {
            destroy: HashingTest_usize::dtor,
            delete: |p0| unsafe {
                HashingTest_usize::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u16 {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_u16),
    pub delete: unsafe fn(*mut HashingTest_u16),
    pub SetUp: unsafe fn(*mut HashingTest_u16),
    pub TearDown: unsafe fn(*mut HashingTest_u16),
    pub TestBody: unsafe fn(*mut HashingTest_u16),
    pub Setup: unsafe fn(*mut HashingTest_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_u16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_u16_vtable {
        destroy: HashingTest_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_f64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_f32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_isize_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_usize_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }
}

impl HashingTest_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_i64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_u64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest_f64 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_f32 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_i32 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_i64 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_isize {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_i16 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_i8 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_u8 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_u32 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_u64 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_usize {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

impl HashingTest_u16 {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_f64_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_f64);
        let e = rt::room!(equal_to_f64);
        rt::large!(values, [f64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f64::rng(this as *mut HashingTest_f64),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_f64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_f64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_f32_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_f32);
        let e = rt::room!(equal_to_f32);
        rt::large!(values, [f32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f32::rng(this as *mut HashingTest_f32),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_f32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_f32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_i32_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_i32);
        let e = rt::room!(equal_to_i32);
        rt::large!(values, [i32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i32::rng(this as *mut HashingTest_i32),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_i64_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_i64);
        let e = rt::room!(equal_to_i64);
        rt::large!(values, [i64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i64::rng(this as *mut HashingTest_i64),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_isize_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_isize);
        let e = rt::room!(equal_to_isize);
        rt::large!(values, [isize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_isize::rng(this as *mut HashingTest_isize),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_isize(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_isize(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_i16_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_i16);
        let e = rt::room!(equal_to_i16);
        rt::large!(values, [i16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i16::rng(this as *mut HashingTest_i16),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i16(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i16(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_i8_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(base_hash_i8_77ba9);
        let e = rt::room!(equal_to_i8);
        rt::large!(values, [i8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i8::rng(this as *mut HashingTest_i8),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_u8_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_u8);
        let e = rt::room!(equal_to_u8);
        rt::large!(values, [u8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u8::rng(this as *mut HashingTest_u8),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u8(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u8(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_u32_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_u32);
        let e = rt::room!(equal_to_u32);
        rt::large!(values, [u32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u32::rng(this as *mut HashingTest_u32),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_u64_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_u64);
        let e = rt::room!(equal_to_u64);
        rt::large!(values, [u64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u64::rng(this as *mut HashingTest_u64),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_usize_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_usize);
        let e = rt::room!(equal_to_usize);
        rt::large!(values, [usize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_usize::rng(this as *mut HashingTest_usize),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_usize(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_usize(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.__Cr_call_usize_ref_usize_ref_const_38365(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16),
    pub Setup:
        unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_u16_vtable {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(hash_u16);
        let e = rt::room!(equal_to_u16);
        rt::large!(values, [u16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u16::rng(this as *mut HashingTest_u16),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_74 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u16(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_74 = rt::guard(&raw mut gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_75 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u16(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_75 = rt::guard(&raw mut gtest_trace_75);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_EqualToImpliesSameHashCode_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_EqualToImpliesSameHashCode_registered_() {
    *gtest_HashingTest_EqualToImpliesSameHashCode_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_e722::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    69,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"EqualToImpliesSameHashCode".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_f64_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest_f64::rng(this as *mut HashingTest_f64),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            let h = rt::room!(hash_f64);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_f64(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_f32_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest_f32::rng(this as *mut HashingTest_f32),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            let h = rt::room!(hash_f32);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_f32(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_i32_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i32::rng(this as *mut HashingTest_i32),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            let h = rt::room!(hash_i32);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i32(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_i64_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i64::rng(this as *mut HashingTest_i64),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            let h = rt::room!(hash_i64);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i64(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_isize_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_isize::rng(this as *mut HashingTest_isize),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            let h = rt::room!(hash_isize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_isize(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_i16_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i16::rng(this as *mut HashingTest_i16),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            let h = rt::room!(hash_i16);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i16(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_i8_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i8::rng(this as *mut HashingTest_i8),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            let h = rt::room!(base_hash_i8_77ba9);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &crate::src::base::hashing::hash_value(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_u8_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u8::rng(this as *mut HashingTest_u8),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            let h = rt::room!(hash_u8);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u8(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_u32_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u32::rng(this as *mut HashingTest_u32),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            let h = rt::room!(hash_u32);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u32(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_u64_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u64::rng(this as *mut HashingTest_u64),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            let h = rt::room!(hash_u64);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u64(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_usize_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_usize::rng(this as *mut HashingTest_usize),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            let h = rt::room!(hash_usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_usize(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16),
    pub Setup: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashEqualsHashValue_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_u16_vtable {
        destroy: HashingTest_HashEqualsHashValue_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashEqualsHashValue_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u16::rng(this as *mut HashingTest_u16),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            let h = rt::room!(hash_u16);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u16(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_HashEqualsHashValue_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashEqualsHashValue_registered_() {
    *gtest_HashingTest_HashEqualsHashValue_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_20b3::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    83,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"HashEqualsHashValue".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_f64_vtable {
        destroy: HashingTest_HashIsStateless_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_f64);
        let h2 = rt::room!(hash_f64);
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest_f64::rng(this as *mut HashingTest_f64),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_f32_vtable {
        destroy: HashingTest_HashIsStateless_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_f32);
        let h2 = rt::room!(hash_f32);
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest_f32::rng(this as *mut HashingTest_f32),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_i32_vtable {
        destroy: HashingTest_HashIsStateless_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_i32);
        let h2 = rt::room!(hash_i32);
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i32::rng(this as *mut HashingTest_i32),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_i64_vtable {
        destroy: HashingTest_HashIsStateless_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_i64);
        let h2 = rt::room!(hash_i64);
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i64::rng(this as *mut HashingTest_i64),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_isize_vtable {
        destroy: HashingTest_HashIsStateless_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_isize);
        let h2 = rt::room!(hash_isize);
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_isize::rng(this as *mut HashingTest_isize),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_i16_vtable {
        destroy: HashingTest_HashIsStateless_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_i16);
        let h2 = rt::room!(hash_i16);
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i16::rng(this as *mut HashingTest_i16),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_i8_vtable {
        destroy: HashingTest_HashIsStateless_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(base_hash_i8_77ba9);
        let h2 = rt::room!(base_hash_i8_77ba9);
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i8::rng(this as *mut HashingTest_i8),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_u8_vtable {
        destroy: HashingTest_HashIsStateless_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_u8);
        let h2 = rt::room!(hash_u8);
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u8::rng(this as *mut HashingTest_u8),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_u32_vtable {
        destroy: HashingTest_HashIsStateless_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_u32);
        let h2 = rt::room!(hash_u32);
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u32::rng(this as *mut HashingTest_u32),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_u64_vtable {
        destroy: HashingTest_HashIsStateless_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_u64);
        let h2 = rt::room!(hash_u64);
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u64::rng(this as *mut HashingTest_u64),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_usize_vtable {
        destroy: HashingTest_HashIsStateless_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_usize);
        let h2 = rt::room!(hash_usize);
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_usize::rng(this as *mut HashingTest_usize),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16),
    pub Setup: unsafe fn(*mut HashingTest_HashIsStateless_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsStateless_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_u16_vtable {
        destroy: HashingTest_HashIsStateless_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsStateless_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h1 = rt::room!(hash_u16);
        let h2 = rt::room!(hash_u16);
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u16::rng(this as *mut HashingTest_u16),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_HashIsStateless_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashIsStateless_registered_() {
    *gtest_HashingTest_HashIsStateless_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_1288::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    92,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsStateless".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_f64_vtable {
            destroy: HashingTest_HashIsOkish_Test_f64::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_f64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_f64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_f64);
        set_f64::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest_f64::rng(this as *mut HashingTest_f64),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            set_f64::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_f64::begin(&raw mut vs);
        let end_1 = set_f64::end(&raw mut vs);
        while op_ne___tree_const_iterator_f64_282d_ref(begin_1, end_1) {
            {
                let mut v: *const f64 = __tree_const_iterator_f64_282d::op_deref(&raw const begin_1);
                let h = rt::room!(hash_f64);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_f64_282d::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_f64::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_f32_vtable {
            destroy: HashingTest_HashIsOkish_Test_f32::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_f32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_f32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_f32);
        set_f32::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest_f32::rng(this as *mut HashingTest_f32),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            set_f32::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_f32::begin(&raw mut vs);
        let end_1 = set_f32::end(&raw mut vs);
        while op_ne___tree_const_iterator_f32_d918_ref(begin_1, end_1) {
            {
                let mut v: *const f32 = __tree_const_iterator_f32_d918::op_deref(&raw const begin_1);
                let h = rt::room!(hash_f32);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_f32_d918::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_f32::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_i32_vtable {
            destroy: HashingTest_HashIsOkish_Test_i32::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_i32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_i32);
        set_i32::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i32::rng(this as *mut HashingTest_i32),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_i32::begin(&raw mut vs);
        let end_1 = set_i32::end(&raw mut vs);
        while op_ne___tree_const_iterator_i32_50d3_ref(begin_1, end_1) {
            {
                let mut v: *const i32 = __tree_const_iterator_i32_50d3::op_deref(&raw const begin_1);
                let h = rt::room!(hash_i32);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i32::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_i64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_i64_vtable {
            destroy: HashingTest_HashIsOkish_Test_i64::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_i64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_i64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_i64);
        set_i64::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i64::rng(this as *mut HashingTest_i64),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            set_i64::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_i64::begin(&raw mut vs);
        let end_1 = set_i64::end(&raw mut vs);
        while op_ne___tree_const_iterator_i64_5b45_ref(begin_1, end_1) {
            {
                let mut v: *const i64 = __tree_const_iterator_i64_5b45::op_deref(&raw const begin_1);
                let h = rt::room!(hash_i64);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_i64_5b45::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i64::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsOkish_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsOkish_Test_isize_vtable {
        destroy: HashingTest_HashIsOkish_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsOkish_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsOkish_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsOkish_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_isize);
        set_isize::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_isize::rng(this as *mut HashingTest_isize),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            set_isize::__Cr_insert_isize_ref_68fd4(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_isize::begin(&raw mut vs);
        let end_1 = set_isize::end(&raw mut vs);
        while op_ne___tree_const_iterator_isize_503c_ref(begin_1, end_1) {
            {
                let mut v: *const isize = __tree_const_iterator_isize_503c::op_deref(&raw const begin_1);
                let h = rt::room!(hash_isize);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_isize_503c::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_isize::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_i16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_i16_vtable {
            destroy: HashingTest_HashIsOkish_Test_i16::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_i16::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_i16::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_i16);
        set_i16::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i16::rng(this as *mut HashingTest_i16),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            set_i16::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_i16::begin(&raw mut vs);
        let end_1 = set_i16::end(&raw mut vs);
        while op_ne___tree_const_iterator_i16_f842_ref(begin_1, end_1) {
            {
                let mut v: *const i16 = __tree_const_iterator_i16_f842::op_deref(&raw const begin_1);
                let h = rt::room!(hash_i16);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_i16_f842::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i16::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_i8_vtable {
            destroy: HashingTest_HashIsOkish_Test_i8::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_i8::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_i8);
        set_i8::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i8::rng(this as *mut HashingTest_i8),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            set_i8::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_i8::begin(&raw mut vs);
        let end_1 = set_i8::end(&raw mut vs);
        while op_ne___tree_const_iterator_i8_db20_ref(begin_1, end_1) {
            {
                let mut v: *const i8 = __tree_const_iterator_i8_db20::op_deref(&raw const begin_1);
                let h = rt::room!(base_hash_i8_77ba9);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_i8_db20::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i8::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_u8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_u8_vtable {
            destroy: HashingTest_HashIsOkish_Test_u8::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_u8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_u8::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_u8);
        set_u8::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u8::rng(this as *mut HashingTest_u8),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            set_u8::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_u8::begin(&raw mut vs);
        let end_1 = set_u8::end(&raw mut vs);
        while op_ne___tree_const_iterator_u8_7503_ref(begin_1, end_1) {
            {
                let mut v: *const u8 = __tree_const_iterator_u8_7503::op_deref(&raw const begin_1);
                let h = rt::room!(hash_u8);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_u8_7503::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u8::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_u32_vtable {
            destroy: HashingTest_HashIsOkish_Test_u32::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_u32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_u32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_u32);
        set_u32::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u32::rng(this as *mut HashingTest_u32),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            set_u32::__Cr_insert_u32_ref_cc683(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_u32::begin(&raw mut vs);
        let end_1 = set_u32::end(&raw mut vs);
        while op_ne___tree_const_iterator_u32_9018_ref(begin_1, end_1) {
            {
                let mut v: *const u32 = __tree_const_iterator_u32_9018::op_deref(&raw const begin_1);
                let h = rt::room!(hash_u32);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_u32_9018::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u32::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_u64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_u64_vtable {
            destroy: HashingTest_HashIsOkish_Test_u64::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_u64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_u64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_u64);
        set_u64::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u64::rng(this as *mut HashingTest_u64),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            set_u64::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_u64::begin(&raw mut vs);
        let end_1 = set_u64::end(&raw mut vs);
        while op_ne___tree_const_iterator_u64_2eff_ref(begin_1, end_1) {
            {
                let mut v: *const u64 = __tree_const_iterator_u64_2eff::op_deref(&raw const begin_1);
                let h = rt::room!(hash_u64);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_u64_2eff::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u64::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsOkish_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsOkish_Test_usize_vtable {
        destroy: HashingTest_HashIsOkish_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashIsOkish_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsOkish_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashIsOkish_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_usize);
        set_usize::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_usize::rng(this as *mut HashingTest_usize),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            set_usize::__Cr_insert_usize_ref_aaf95(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_usize::begin(&raw mut vs);
        let end_1 = set_usize::end(&raw mut vs);
        while op_ne___tree_const_iterator_usize_1501_ref(begin_1, end_1) {
            {
                let mut v: *const usize = __tree_const_iterator_usize_1501::op_deref(&raw const begin_1);
                let h = rt::room!(hash_usize);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_usize_1501::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_usize::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16),
    pub Setup: unsafe fn(*mut HashingTest_HashIsOkish_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashIsOkish_Test_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_u16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_u16_vtable {
            destroy: HashingTest_HashIsOkish_Test_u16::dtor,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test_u16::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test_u16::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_HashIsOkish_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut vs = rt::room!(set_u16);
        set_u16::ctor(&raw mut vs);
        let _vs = rt::guard(&raw mut vs);
        for _ in 0..128usize {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u16::rng(this as *mut HashingTest_u16),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            set_u16::insert(&raw mut vs, &raw const v);
        }
        let mut hs = rt::room!(set_usize);
        set_usize::ctor(&raw mut hs);
        let _hs = rt::guard(&raw mut hs);
        let mut begin_1 = set_u16::begin(&raw mut vs);
        let end_1 = set_u16::end(&raw mut vs);
        while op_ne___tree_const_iterator_u16_46ca_ref(begin_1, end_1) {
            {
                let mut v: *const u16 = __tree_const_iterator_u16_46ca::op_deref(&raw const begin_1);
                let h = rt::room!(hash_u16);
                set_usize::__Cr_insert_usize_ref_5b593(&raw mut hs, &mut h.call(*v));
            }
            __tree_const_iterator_u16_46ca::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u16::size(&raw const vs) / 4),
                &set_usize::size(&raw const hs),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_HashIsOkish_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashIsOkish_registered_() {
    *gtest_HashingTest_HashIsOkish_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_9405::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    101,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsOkish".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_f64_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [f64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f64::rng(this as *mut HashingTest_f64),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_f64_ptr(values as *mut f64, (values as *mut f64).add(size_of::<[i8; 128]>())),
                &hash_value_f64_128_f64_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_f32_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [f32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f32::rng(this as *mut HashingTest_f32),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_f32_ptr(values as *mut f32, (values as *mut f32).add(size_of::<[i8; 128]>())),
                &hash_value_f32_128_f32_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_i32_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i32::rng(this as *mut HashingTest_i32),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i32_ptr(values as *mut i32, (values as *mut i32).add(size_of::<[i8; 128]>())),
                &hash_value_i32_128_i32_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_i64_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i64::rng(this as *mut HashingTest_i64),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i64_ptr(values as *mut i64, (values as *mut i64).add(size_of::<[i8; 128]>())),
                &hash_value_i64_128_i64_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_isize_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [isize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_isize::rng(this as *mut HashingTest_isize),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_isize_ptr(values as *mut isize, (values as *mut isize).add(size_of::<[i8; 128]>())),
                &hash_value_isize_128_isize_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_i16_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i16::rng(this as *mut HashingTest_i16),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i16_ptr(values as *mut i16, (values as *mut i16).add(size_of::<[i8; 128]>())),
                &hash_value_i16_128_i16_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_i8_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i8::rng(this as *mut HashingTest_i8),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i8_ptr(values as *mut i8, (values as *mut i8).add(size_of::<[i8; 128]>())),
                &hash_value_i8_128_i8_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_u8_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u8::rng(this as *mut HashingTest_u8),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u8_ptr(values as *mut u8, (values as *mut u8).add(size_of::<[i8; 128]>())),
                &hash_value_u8_128_u8_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_u32_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u32::rng(this as *mut HashingTest_u32),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u32_ptr(values as *mut u32, (values as *mut u32).add(size_of::<[i8; 128]>())),
                &hash_value_u32_128_u32_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_u64_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u64::rng(this as *mut HashingTest_u64),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u64_ptr(values as *mut u64, (values as *mut u64).add(size_of::<[i8; 128]>())),
                &hash_value_u64_128_u64_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_usize_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [usize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_usize::rng(this as *mut HashingTest_usize),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_usize_ptr(values as *mut usize, (values as *mut usize).add(size_of::<[i8; 128]>())),
                &hash_value_usize_128_usize_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16),
    pub Setup:
        unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_u16_vtable {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u16::rng(this as *mut HashingTest_u16),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u16_ptr(values as *mut u16, (values as *mut u16).add(size_of::<[i8; 128]>())),
                &hash_value_u16_128_u16_array_ref(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_HashValueArrayUsesHashRange_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashValueArrayUsesHashRange_registered_() {
    *gtest_HashingTest_HashValueArrayUsesHashRange_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_63f4::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    116,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"HashValueArrayUsesHashRange".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_f64_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [f64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f64::rng(this as *mut HashingTest_f64),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        let expected = hash_range_f64_ptr(values as *mut f64, (values as *mut f64).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_f64::new_128(values);
        let const_dynamic_span = span_const_f64::new_128(values);
        let static_span = span_f64_128::new(values);
        let const_static_span = span_const_f64_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_f64 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_f64 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_f64_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_f64_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_f64_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_f64_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_f64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_f64_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_f64(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_f64(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_f64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_f64_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_f64_ptr(values as *mut f64, values as *mut f64);
        let empty_dynamic_span = span_f64::new();
        let empty_const_dynamic_span = span_const_f64::new();
        let empty_static_span = span_f64_0::new_f64_ptr(values as *mut f64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_f64 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_f64 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_f64_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_f64_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_f64_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_f64_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_f64(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_f64(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_f64_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_f32_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [f32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f32::rng(this as *mut HashingTest_f32),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        let expected = hash_range_f32_ptr(values as *mut f32, (values as *mut f32).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_f32::new_128(values);
        let const_dynamic_span = span_const_f32::new_128(values);
        let static_span = span_f32_128::new(values);
        let const_static_span = span_const_f32_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_f32 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_f32 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_f32_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_f32_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_f32_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_f32_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_f32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_f32_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_f32(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_f32(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_f32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_f32_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_f32_ptr(values as *mut f32, values as *mut f32);
        let empty_dynamic_span = span_f32::new();
        let empty_const_dynamic_span = span_const_f32::new();
        let empty_static_span = span_f32_0::new_f32_ptr(values as *mut f32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_f32 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_f32 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_f32_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_f32_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_f32_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_f32_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_f32(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_f32(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_f32_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_i32_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i32::rng(this as *mut HashingTest_i32),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        let expected = hash_range_i32_ptr(values as *mut i32, (values as *mut i32).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_i32::new_128(values);
        let const_dynamic_span = span_const_i32::new_128(values);
        let static_span = span_i32_128::new(values);
        let const_static_span = span_const_i32_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_i32 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_i32 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_i32_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_i32_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_i32_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i32_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_i32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i32_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i32(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i32(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i32_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_i32_ptr(values as *mut i32, values as *mut i32);
        let empty_dynamic_span = span_i32::new();
        let empty_const_dynamic_span = span_const_i32::new();
        let empty_static_span = span_i32_0::new_i32_ptr(values as *mut i32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_i32 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_i32 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_i32_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i32_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_i32_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i32_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i32(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_i32(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i32_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_i64_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i64::rng(this as *mut HashingTest_i64),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        let expected = hash_range_i64_ptr(values as *mut i64, (values as *mut i64).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_i64::new_128(values);
        let const_dynamic_span = span_const_i64::new_128(values);
        let static_span = span_i64_128::new(values);
        let const_static_span = span_const_i64_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_i64 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_i64 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_i64_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_i64_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_i64_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i64_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_i64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i64_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i64(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i64(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i64_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_i64_ptr(values as *mut i64, values as *mut i64);
        let empty_dynamic_span = span_i64::new();
        let empty_const_dynamic_span = span_const_i64::new();
        let empty_static_span = span_i64_0::new_i64_ptr(values as *mut i64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_i64 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_i64 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_i64_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i64_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_i64_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i64_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i64(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_i64(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i64_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_isize_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [isize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_isize::rng(this as *mut HashingTest_isize),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        let expected = hash_range_isize_ptr(values as *mut isize, (values as *mut isize).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_isize::new_128(values);
        let const_dynamic_span = span_const_isize::new_128(values);
        let static_span = span_isize_128::new(values);
        let const_static_span = span_const_isize_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_isize { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_isize { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_isize_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_isize_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_isize_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_isize_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_isize_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_isize_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_isize(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_isize(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_isize_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_isize_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_isize_ptr(values as *mut isize, values as *mut isize);
        let empty_dynamic_span = span_isize::new();
        let empty_const_dynamic_span = span_const_isize::new();
        let empty_static_span = span_isize_0::new_isize_ptr(values as *mut isize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_isize { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_isize { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_isize_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_isize_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_isize_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_isize_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_isize(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_isize(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_isize_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_i16_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i16::rng(this as *mut HashingTest_i16),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        let expected = hash_range_i16_ptr(values as *mut i16, (values as *mut i16).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_i16::new_128(values);
        let const_dynamic_span = span_const_i16::new_128(values);
        let static_span = span_i16_128::new(values);
        let const_static_span = span_const_i16_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_i16 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_i16 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_i16_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_i16_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_i16_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i16_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_i16_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i16_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i16(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i16(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i16_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i16_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_i16_ptr(values as *mut i16, values as *mut i16);
        let empty_dynamic_span = span_i16::new();
        let empty_const_dynamic_span = span_const_i16::new();
        let empty_static_span = span_i16_0::new_i16_ptr(values as *mut i16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_i16 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_i16 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_i16_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i16_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_i16_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i16_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i16(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_i16(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i16_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_i8_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [i8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i8::rng(this as *mut HashingTest_i8),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        let expected = hash_range_i8_ptr(values as *mut i8, (values as *mut i8).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_i8::new_128(values);
        let const_dynamic_span = span_const_i8::new_128(values);
        let static_span = span_i8_128::new(values);
        let const_static_span = span_const_i8_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_i8 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_i8 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_i8_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_i8_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_i8_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i8_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_i8_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_i8_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i8(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i8(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_i8_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_i8_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_i8_ptr(values as *mut i8, values as *mut i8);
        let empty_dynamic_span = span_i8::new();
        let empty_const_dynamic_span = span_const_i8::new();
        let empty_static_span = span_i8_0::new_i8_ptr(values as *mut i8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_i8 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_i8 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_i8_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i8_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_i8_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_i8_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i8(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_i8(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_i8_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_u8_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u8::rng(this as *mut HashingTest_u8),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        let expected = hash_range_u8_ptr(values as *mut u8, (values as *mut u8).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_u8::new_128(values);
        let const_dynamic_span = span_const_u8::new_128(values);
        let static_span = span_u8_128::new(values);
        let const_static_span = span_const_u8_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_u8 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_u8 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_u8_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_u8_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_u8_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u8_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_u8_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u8_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u8(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u8(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u8_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u8_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_u8_ptr(values as *mut u8, values as *mut u8);
        let empty_dynamic_span = span_u8::new();
        let empty_const_dynamic_span = span_const_u8::new();
        let empty_static_span = span_u8_0::new_u8_ptr(values as *mut u8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_u8 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_u8 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_u8_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u8_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_u8_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u8_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u8(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_u8(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u8_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_u32_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u32::rng(this as *mut HashingTest_u32),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        let expected = hash_range_u32_ptr(values as *mut u32, (values as *mut u32).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_u32::new_128(values);
        let const_dynamic_span = span_const_u32::new_128(values);
        let static_span = span_u32_128::new(values);
        let const_static_span = span_const_u32_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_u32 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_u32 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_u32_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_u32_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_u32_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u32_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_u32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u32_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u32(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u32(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u32_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u32_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_u32_ptr(values as *mut u32, values as *mut u32);
        let empty_dynamic_span = span_u32::new();
        let empty_const_dynamic_span = span_const_u32::new();
        let empty_static_span = span_u32_0::new_u32_ptr(values as *mut u32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_u32 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_u32 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_u32_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u32_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_u32_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u32_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u32(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_u32(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u32_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_u64_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u64::rng(this as *mut HashingTest_u64),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        let expected = hash_range_u64_ptr(values as *mut u64, (values as *mut u64).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_u64::new_128(values);
        let const_dynamic_span = span_const_u64::new_128(values);
        let static_span = span_u64_128::new(values);
        let const_static_span = span_const_u64_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_u64 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_u64 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_u64_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_u64_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_u64_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u64_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_u64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u64_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u64(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u64(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u64_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u64_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_u64_ptr(values as *mut u64, values as *mut u64);
        let empty_dynamic_span = span_u64::new();
        let empty_const_dynamic_span = span_const_u64::new();
        let empty_static_span = span_u64_0::new_u64_ptr(values as *mut u64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_u64 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_u64 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_u64_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u64_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_u64_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u64_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u64(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_u64(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u64_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_usize_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [usize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_usize::rng(this as *mut HashingTest_usize),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        let expected = hash_range_usize_ptr(values as *mut usize, (values as *mut usize).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_usize::new_128(values);
        let const_dynamic_span = span_const_usize::new_128(values);
        let static_span = span_usize_128::new(values);
        let const_static_span = span_const_usize_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_usize { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_usize { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_usize_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_usize_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_usize_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_usize_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_usize_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_usize_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_usize(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_usize(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_usize_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_usize_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_usize_ptr(values as *mut usize, values as *mut usize);
        let empty_dynamic_span = span_usize::new();
        let empty_const_dynamic_span = span_const_usize::new();
        let empty_static_span = span_usize_0::new_usize_ptr(values as *mut usize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_usize { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_usize { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_usize_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_usize_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_usize_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_usize_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_usize(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_usize(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_usize_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16),
    pub Setup: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashSpanUsesHashRange_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_u16_vtable {
        destroy: HashingTest_HashSpanUsesHashRange_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(values, [u16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u16::rng(this as *mut HashingTest_u16),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        let expected = hash_range_u16_ptr(values as *mut u16, (values as *mut u16).add(size_of::<[i8; 128]>()));
        let dynamic_span = span_u16::new_128(values);
        let const_dynamic_span = span_const_u16::new_128(values);
        let static_span = span_u16_128::new(values);
        let const_static_span = span_const_u16_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_u16 { _empty: 0 }.call(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_span_const_u16 { _empty: 0 }.call(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash_span_u16_128 { _empty: 0 }.call(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash_span_const_u16_128 { _empty: 0 }.call(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_u16_18446744073709551615(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u16_18446744073709551615(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &hash_value_u16_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_const_u16_128(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let expected_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u16(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u16(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_u16_128(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::Combine_span_const_u16_128(const_static_span),
            );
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let expected_empty = hash_range_u16_ptr(values as *mut u16, values as *mut u16);
        let empty_dynamic_span = span_u16::new();
        let empty_const_dynamic_span = span_const_u16::new();
        let empty_static_span = span_u16_0::new_u16_ptr(values as *mut u16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_u16 { _empty: 0 }.call(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_span_const_u16 { _empty: 0 }.call(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash_span_u16_0 { _empty: 0 }.call(empty_static_span),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u16_18446744073709551615(empty_dynamic_span),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_const_u16_18446744073709551615(empty_const_dynamic_span),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &hash_value_u16_0(empty_static_span),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        let expected_empty_combined: usize = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u16(empty_dynamic_span),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_const_u16(empty_const_dynamic_span),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::Combine_span_u16_0(empty_static_span),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_HashSpanUsesHashRange_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashSpanUsesHashRange_registered_() {
    *gtest_HashingTest_HashSpanUsesHashRange_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_065b::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    122,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"HashSpanUsesHashRange".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_f64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_f64_vtable {
            destroy: HashingTest_BitEqualTo_Test_f64::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_f64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_f64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f64);
        for _ in 0..128usize {
            let mut v1 = 0.0f64;
            let mut v2 = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest_f64::rng(this as *mut HashingTest_f64),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_f64::rng(this as *mut HashingTest_f64),
                &raw mut v2 as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_f64_f64_f64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_f64_f64_f64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<f64>())
                        == 0),
                    &pred.call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_f32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_f32_vtable {
            destroy: HashingTest_BitEqualTo_Test_f32::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_f32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_f32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f32);
        for _ in 0..128usize {
            let mut v1 = 0.0f32;
            let mut v2 = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest_f32::rng(this as *mut HashingTest_f32),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_f32::rng(this as *mut HashingTest_f32),
                &raw mut v2 as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_f32_f32_f32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_f32_f32_f32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<f32>())
                        == 0),
                    &pred.call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_i32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_i32_vtable {
            destroy: HashingTest_BitEqualTo_Test_i32::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_i32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_i32);
        for _ in 0..128usize {
            let mut v1: i32 = 0;
            let mut v2: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i32::rng(this as *mut HashingTest_i32),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_i32::rng(this as *mut HashingTest_i32),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i32_i32_i32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i32_i32_i32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i32>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_i32)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_i64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_i64_vtable {
            destroy: HashingTest_BitEqualTo_Test_i64::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_i64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_i64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_i64);
        for _ in 0..128usize {
            let mut v1: i64 = 0;
            let mut v2: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i64::rng(this as *mut HashingTest_i64),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_i64::rng(this as *mut HashingTest_i64),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i64_i64_i64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i64_i64_i64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i64>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_i64)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_isize_VTABLE: rt::Const<
    (rt::VTable<HashingTest_BitEqualTo_Test_isize_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualTo_Test_isize_vtable {
        destroy: HashingTest_BitEqualTo_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualTo_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualTo_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualTo_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_isize);
        for _ in 0..128usize {
            let mut v1: isize = 0;
            let mut v2: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_isize::rng(this as *mut HashingTest_isize),
                &raw mut v1 as *mut rt::c_void,
                size_of::<isize>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_isize::rng(this as *mut HashingTest_isize),
                &raw mut v2 as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_isize_isize_isize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_isize_isize_isize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<isize>(),
                    ) == 0),
                    &(*(&raw mut pred as *const equal_to_isize)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_i16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_i16_vtable {
            destroy: HashingTest_BitEqualTo_Test_i16::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_i16::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_i16::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_i16);
        for _ in 0..128usize {
            let mut v1: i16 = 0;
            let mut v2: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i16::rng(this as *mut HashingTest_i16),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i16>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_i16::rng(this as *mut HashingTest_i16),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i16_i16_i16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i16_i16_i16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i16>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_i16)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_i8_vtable {
            destroy: HashingTest_BitEqualTo_Test_i8::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_i8::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_i8);
        for _ in 0..128usize {
            let mut v1: i8 = 0;
            let mut v2: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_i8::rng(this as *mut HashingTest_i8),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i8>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_i8::rng(this as *mut HashingTest_i8),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i8_i8_i8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_i8_i8_i8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i8>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_i8)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_u8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_u8_vtable {
            destroy: HashingTest_BitEqualTo_Test_u8::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_u8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_u8::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_u8);
        for _ in 0..128usize {
            let mut v1: u8 = 0;
            let mut v2: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u8::rng(this as *mut HashingTest_u8),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u8>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_u8::rng(this as *mut HashingTest_u8),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u8_u8_u8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u8_u8_u8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u8>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_u8)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_u32_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_u32_vtable {
            destroy: HashingTest_BitEqualTo_Test_u32::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_u32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_u32::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_u32);
        for _ in 0..128usize {
            let mut v1: u32 = 0;
            let mut v2: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u32::rng(this as *mut HashingTest_u32),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_u32::rng(this as *mut HashingTest_u32),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u32_u32_u32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u32_u32_u32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u32>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_u32)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_u64_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_u64_vtable {
            destroy: HashingTest_BitEqualTo_Test_u64::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_u64::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_u64::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_u64);
        for _ in 0..128usize {
            let mut v1: u64 = 0;
            let mut v2: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u64::rng(this as *mut HashingTest_u64),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_u64::rng(this as *mut HashingTest_u64),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u64_u64_u64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u64_u64_u64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u64>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_u64)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_usize_VTABLE: rt::Const<
    (rt::VTable<HashingTest_BitEqualTo_Test_usize_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualTo_Test_usize_vtable {
        destroy: HashingTest_BitEqualTo_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualTo_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualTo_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualTo_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_usize);
        for _ in 0..128usize {
            let mut v1: usize = 0;
            let mut v2: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_usize::rng(this as *mut HashingTest_usize),
                &raw mut v1 as *mut rt::c_void,
                size_of::<usize>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_usize::rng(this as *mut HashingTest_usize),
                &raw mut v2 as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_usize_usize_usize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_usize_usize_usize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<usize>(),
                    ) == 0),
                    &(*(&raw mut pred as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualTo_Test_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_u16_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_u16_vtable {
            destroy: HashingTest_BitEqualTo_Test_u16::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test_u16::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test_u16::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualTo_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pred = rt::room!(bit_equal_to_u16);
        for _ in 0..128usize {
            let mut v1: u16 = 0;
            let mut v2: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest_u16::rng(this as *mut HashingTest_u16),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u16>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest_u16::rng(this as *mut HashingTest_u16),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u16_u16_u16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                AssertPred2Helper_bit_equal_to_u16_u16_u16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u16>())
                        == 0),
                    &(*(&raw mut pred as *const equal_to_u16)).call(v1, v2),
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
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_BitEqualTo_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_BitEqualTo_registered_() {
    *gtest_HashingTest_BitEqualTo_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_6bb4::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    171,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualTo".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_f64 {
    pub base: HashingTest_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_f64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_f64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_f64_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_f64::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_f64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f64::ctor(this as *mut HashingTest_f64);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(bit_hash_f64);
        let e = rt::room!(bit_equal_to_f64);
        rt::large!(values, [f64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f64::rng(this as *mut HashingTest_f64),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_f64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_f64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f64::dtor(this as *mut HashingTest_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_f32 {
    pub base: HashingTest_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_f32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_f32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_f32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_f32_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_f32::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_f32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_f32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_f32::ctor(this as *mut HashingTest_f32);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(bit_hash_f32);
        let e = rt::room!(bit_equal_to_f32);
        rt::large!(values, [f32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_f32::rng(this as *mut HashingTest_f32),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_f32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_f32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if e.call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_f32::dtor(this as *mut HashingTest_f32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i32 {
    pub base: HashingTest_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_i32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_i32_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_i32::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_i32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i32::ctor(this as *mut HashingTest_i32);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_i32);
        let mut e = rt::room!(bit_equal_to_i32);
        rt::large!(values, [i32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i32::rng(this as *mut HashingTest_i32),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_i32)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_i32)).call(v1),
                                                    &(*(&raw mut h as *const hash_i32)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i32::dtor(this as *mut HashingTest_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i64 {
    pub base: HashingTest_i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_i64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_i64_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_i64::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_i64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_i64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_i64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i64::ctor(this as *mut HashingTest_i64);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_i64);
        let mut e = rt::room!(bit_equal_to_i64);
        rt::large!(values, [i64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i64::rng(this as *mut HashingTest_i64),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_i64)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_i64)).call(v1),
                                                    &(*(&raw mut h as *const hash_i64)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i64::dtor(this as *mut HashingTest_i64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_isize {
    pub base: HashingTest_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_isize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_isize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_isize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_isize_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_isize::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_isize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_isize::ctor(this as *mut HashingTest_isize);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_isize);
        let mut e = rt::room!(bit_equal_to_isize);
        rt::large!(values, [isize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_isize::rng(this as *mut HashingTest_isize),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_isize(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_isize(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_isize)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_isize)).call(v1),
                                                    &(*(&raw mut h as *const hash_isize)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_isize::dtor(this as *mut HashingTest_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i16 {
    pub base: HashingTest_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_i16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_i16_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_i16::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_i16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i16::ctor(this as *mut HashingTest_i16);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_i16);
        let mut e = rt::room!(bit_equal_to_i16);
        rt::large!(values, [i16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i16::rng(this as *mut HashingTest_i16),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i16(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i16(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_i16)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_i16)).call(v1),
                                                    &(*(&raw mut h as *const hash_i16)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i16::dtor(this as *mut HashingTest_i16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i8 {
    pub base: HashingTest_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_i8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_i8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_i8_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_i8::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_i8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_i8::ctor(this as *mut HashingTest_i8);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_i8);
        let mut e = rt::room!(bit_equal_to_i8);
        rt::large!(values, [i8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_i8::rng(this as *mut HashingTest_i8),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_i8)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const base_hash_i8_77ba9)).call(v1),
                                                    &(*(&raw mut h as *const base_hash_i8_77ba9)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_i8::dtor(this as *mut HashingTest_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u8 {
    pub base: HashingTest_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u8_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_u8_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_u8::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_u8::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u8::ctor(this as *mut HashingTest_u8);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_u8);
        let mut e = rt::room!(bit_equal_to_u8);
        rt::large!(values, [u8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u8::rng(this as *mut HashingTest_u8),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u8(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u8(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_u8)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_u8)).call(v1),
                                                    &(*(&raw mut h as *const hash_u8)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u8::dtor(this as *mut HashingTest_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u32 {
    pub base: HashingTest_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u32_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u32) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_u32_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_u32_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_u32::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_u32::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u32::ctor(this as *mut HashingTest_u32);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_u32);
        let mut e = rt::room!(bit_equal_to_u32);
        rt::large!(values, [u32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u32::rng(this as *mut HashingTest_u32),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u32(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_u32)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_u32)).call(v1),
                                                    &(*(&raw mut h as *const hash_u32)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u32::dtor(this as *mut HashingTest_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u64 {
    pub base: HashingTest_u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u64_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u64) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_u64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_u64_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_u64::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_u64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_u64::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_u64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u64::ctor(this as *mut HashingTest_u64);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_u64);
        let mut e = rt::room!(bit_equal_to_u64);
        rt::large!(values, [u64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u64::rng(this as *mut HashingTest_u64),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u64(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_u64)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_u64)).call(v1),
                                                    &(*(&raw mut h as *const hash_u64)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u64::dtor(this as *mut HashingTest_u64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_usize {
    pub base: HashingTest_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_usize_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_usize) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_usize_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_usize_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_usize::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_usize::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_usize::ctor(this as *mut HashingTest_usize);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_usize);
        let mut e = rt::room!(bit_equal_to_usize);
        rt::large!(values, [usize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_usize::rng(this as *mut HashingTest_usize),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_usize(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_usize(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_usize))
                                            .__Cr_call_usize_ref_usize_ref_const_38365(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_usize)).call(v1),
                                                    &(*(&raw mut h as *const hash_usize)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_usize::dtor(this as *mut HashingTest_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u16 {
    pub base: HashingTest_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_u16_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16),
    pub Setup:
        unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test_u16) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_u16_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_u16_vtable {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test_u16::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test_u16::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HashingTest_u16::ctor(this as *mut HashingTest_u16);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut h = rt::room!(bit_hash_u16);
        let mut e = rt::room!(bit_equal_to_u16);
        rt::large!(values, [u16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest_u16::rng(this as *mut HashingTest_u16),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done: bool = false;
            while !v1_done {
                {
                    let mut gtest_trace_188 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u16(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"v1".as_ptr() as *const [i8; 3],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace_188 = rt::guard(&raw mut gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done: bool = false;
                            while !v2_done {
                                {
                                    let mut gtest_trace_189 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u16(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_a3dc7(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"v2".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_189 = rt::guard(&raw mut gtest_trace_189);
                                    while !v2_done {
                                        if (*(&raw mut e as *const equal_to_u16)).call(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &(*(&raw mut h as *const hash_u16)).call(v1),
                                                    &(*(&raw mut h as *const hash_u16)).call(v2),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashingTest_u16::dtor(this as *mut HashingTest_u16); }
}

pub static gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_() {
    *gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_.p() = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        TypeParameterizedTest_HashingTest_bd55::Register(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::ctor_string(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    183,
                );
                t_1.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualToImpliesSameBitHash".as_ptr(),
            0,
            {
                GenerateNames_65fa(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub x: i32,
    pub y: f64,
}

pub unsafe fn hash_value(v: *const Foo) -> usize { hash_combine_i32_f64((*v).x, &raw const (*v).y) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashUsesArgumentDependentLookup_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashUsesArgumentDependentLookup_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test),
    pub delete: unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test),
    pub SetUp: unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test),
    pub TearDown: unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test),
    pub TestBody: unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test),
    pub Setup:
        unsafe fn(*mut HashingTest_HashUsesArgumentDependentLookup_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_HashUsesArgumentDependentLookup_Test_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashUsesArgumentDependentLookup_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashUsesArgumentDependentLookup_Test_vtable {
        destroy: HashingTest_HashUsesArgumentDependentLookup_Test::dtor,
        delete: |p0| unsafe {
            HashingTest_HashUsesArgumentDependentLookup_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashUsesArgumentDependentLookup_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_HashUsesArgumentDependentLookup_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const HashingTest_HashUsesArgumentDependentLookup_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for x in rt::values_in(HashingTest_HashUsesArgumentDependentLookup_Test_TestBody_kIntValues.p()) {
            let mut x_done: bool = false;
            while !x_done {
                {
                    let mut gtest_trace_214 = rt::room!(ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            &raw mut gtest_trace_214,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            214,
                            Message::op_shl_i32(
                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                    Message::testing_op_shl_i8_array_i8_array_ref_132_e880c(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_214 = rt::guard(&raw mut gtest_trace_214);
                    while !x_done {
                        for y in
                            rt::values_in(HashingTest_HashUsesArgumentDependentLookup_Test_TestBody_kDoubleValues.p())
                        {
                            let mut y_done: bool = false;
                            while !y_done {
                                {
                                    let mut gtest_trace_215 = rt::room!(ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            &raw mut gtest_trace_215,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            215,
                                            Message::op_shl_f64(
                                                Message::testing_op_shl_i8_array_i8_array_ref_132_9ba5f(
                                                    Message::testing_op_shl_i8_array_i8_array_ref_132_e880c(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_215 = rt::guard(&raw mut gtest_trace_215);
                                    while !y_done {
                                        {
                                            let h = rt::room!(hash_Foo);
                                            let mut foo = Foo { x, y };
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"hash_combine(x, y)".as_ptr(),
                                                    c"h(foo)".as_ptr(),
                                                    &hash_combine_i32_f64(x, &raw const y),
                                                    &h.call(&raw const foo),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            218,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_5.live(), a_4);
                                                    }
                                                }
                                            }
                                            let foo_span = span_const_Foo::new_Foo_ptr(&raw mut foo, 1);
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash<std::span<const Foo>>{}(foo_span)".as_ptr(),
                                                    &hash_range_Foo_ptr(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash_span_const_Foo { _empty: 0 }.call(foo_span),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            221,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_8.live(), a_7);
                                                    }
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash_value(foo_span)".as_ptr(),
                                                    &hash_range_Foo_ptr(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash_value_const_Foo_18446744073709551615(foo_span),
                                                );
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            222,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::op_assign(t_11.live(), a_10);
                                                    }
                                                }
                                            }
                                        }
                                        y_done = true;
                                    }
                                }
                            }
                        }
                        x_done = true;
                    }
                }
            }
        }
    }
}

pub static HashingTest_HashUsesArgumentDependentLookup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_HashUsesArgumentDependentLookup_Test_test_info_() {
    *HashingTest_HashUsesArgumentDependentLookup_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5835_d5835);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashUsesArgumentDependentLookup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 208),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                208,
            ),
            __Cr_unique_ptr_5835_d5835::release({
                *t_4.p() = make_unique_8509();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_HashUsesArgumentDependentLookup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static HashingTest_HashUsesArgumentDependentLookup_Test_TestBody_kIntValues: rt::Const<[i32; 6]> =
    rt::Const::new([i32::MIN, -1, 0, 1, 42, i32::MAX]);

pub static HashingTest_HashUsesArgumentDependentLookup_Test_TestBody_kDoubleValues: rt::Const<[f64; 6]> =
    rt::Const::new([f64::MIN_POSITIVE, -1.0, 0.0, 0.0, 1.0, f64::MAX]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToFloat_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToFloat_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToFloat_Test),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToFloat_Test),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToFloat_Test),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToFloat_Test),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToFloat_Test),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualToFloat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToFloat_Test_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualToFloat_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualToFloat_Test_vtable {
            destroy: HashingTest_BitEqualToFloat_Test::dtor,
            delete: |p0| unsafe {
                HashingTest_BitEqualToFloat_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualToFloat_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HashingTest_BitEqualToFloat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_BitEqualToFloat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f32);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(pred.call(0.0, -0.0)),
                expected_result: false,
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
                        string_view { __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), __size_: 45 },
                        229,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(0.0f, -0.0f)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(pred.call(-0.0, 0.0)),
                expected_result: false,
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
                        string_view { __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), __size_: 45 },
                        230,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(-0.0f, 0.0f)".as_ptr(),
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
        let qNaN: f32 = f32::NAN;
        let sNaN: f32 = f32::from_bits(0x7FA00000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            AssertPred2Helper_bit_equal_to_f32_f32_f32(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"qNaN".as_ptr(),
                c"qNaN".as_ptr(),
                pred,
                &raw const qNaN,
                &raw const qNaN,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            AssertPred2Helper_bit_equal_to_f32_f32_f32(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"sNaN".as_ptr(),
                c"sNaN".as_ptr(),
                pred,
                &raw const sNaN,
                &raw const sNaN,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static HashingTest_BitEqualToFloat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_BitEqualToFloat_Test_test_info_() {
    *HashingTest_BitEqualToFloat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a4e);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitEqualToFloat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 227),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_3a4e::release({
                *t_4.p() = make_unique_92cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_BitEqualToFloat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test),
    pub delete: unsafe fn(*mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test),
    pub SetUp: unsafe fn(*mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test),
    pub TearDown: unsafe fn(*mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test),
    pub TestBody: unsafe fn(*mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test),
    pub Setup: unsafe fn(
        *mut HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_vtable {
        destroy: HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test::dtor,
        delete: |p0| unsafe {
            HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(bit_hash_f32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"h(0.0f)".as_ptr(),
                c"h(-0.0f)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_test_info_() {
    *HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21b2);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitHashFloatDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 237),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_21b2::release({
                *t_4.p() = make_unique_1958();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToDouble_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToDouble_Test),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToDouble_Test),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToDouble_Test),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToDouble_Test),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToDouble_Test),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualToDouble_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitEqualToDouble_Test_VTABLE: rt::Const<
    (rt::VTable<HashingTest_BitEqualToDouble_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToDouble_Test_vtable {
        destroy: HashingTest_BitEqualToDouble_Test::dtor,
        delete: |p0| unsafe {
            HashingTest_BitEqualToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitEqualToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_BitEqualToDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f64);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(pred.call(0.0, -0.0)),
                expected_result: false,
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
                        string_view { __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), __size_: 45 },
                        244,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(0.0, -0.0)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(pred.call(-0.0, 0.0)),
                expected_result: false,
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
                        string_view { __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), __size_: 45 },
                        245,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(-0.0, 0.0)".as_ptr(),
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
        let qNaN: f64 = f64::NAN;
        let sNaN: f64 = f64::from_bits(0x7FF4000000000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            AssertPred2Helper_bit_equal_to_f64_f64_f64(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"qNaN".as_ptr(),
                c"qNaN".as_ptr(),
                pred,
                &raw const qNaN,
                &raw const qNaN,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            AssertPred2Helper_bit_equal_to_f64_f64_f64(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"sNaN".as_ptr(),
                c"sNaN".as_ptr(),
                pred,
                &raw const sNaN,
                &raw const sNaN,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static HashingTest_BitEqualToDouble_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HashingTest_BitEqualToDouble_Test_test_info_() {
    *HashingTest_BitEqualToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9988);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitEqualToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 242),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_9988::release({
                *t_4.p() = make_unique_8767();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_BitEqualToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_vtable {
    pub destroy: unsafe fn(*mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test),
    pub delete: unsafe fn(*mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test),
    pub SetUp: unsafe fn(*mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test),
    pub TearDown: unsafe fn(*mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test),
    pub TestBody: unsafe fn(*mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test),
    pub Setup: unsafe fn(
        *mut HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_vtable {
        destroy: HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test::dtor,
        delete: |p0| unsafe {
            HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let h = rt::room!(bit_hash_f64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"h(0.0)".as_ptr(),
                c"h(-0.0)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_test_info_() {
    *HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6f8);
        string::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitHashDoubleDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 252),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_b6f8::release({
                *t_4.p() = make_unique_f176();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
