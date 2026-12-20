// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5835_d5835, make_unique_T_712, unique_ptr_21b2, unique_ptr_33ac, unique_ptr_3a4e, unique_ptr_7ca2,
    unique_ptr_9988, unique_ptr_b6f8, unique_ptr_c521,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_f32_d918,
    __tree_const_iterator_f64_282d, __tree_const_iterator_i16_f842, __tree_const_iterator_i32_50d3,
    __tree_const_iterator_i64_5b45, __tree_const_iterator_i8_db20, __tree_const_iterator_isize_503c,
    __tree_const_iterator_u16_c121, __tree_const_iterator_u32_9018, __tree_const_iterator_u64_2eff,
    __tree_const_iterator_u8_7503, __tree_const_iterator_usize_1501,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::set::{
    set_f32, set_f64, set_i16, set_i32, set_i64, set_i8, set_isize, set_u16, set_u32, set_u64, set_u8, set_usize,
};
use crate::lib::span::{
    __Cr_span_a3ba1, __Cr_span_af3c9, span_const_f32_128, span_const_f64_128, span_const_i16_128, span_const_i32_128,
    span_const_i64_128, span_const_i8_128, span_const_isize_128, span_const_u16_128, span_const_u32_128,
    span_const_u64_128, span_const_u8_128, span_const_usize_128,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::hashing::{
    Hasher, base_hash_value_T_270_08bc5, base_hash_value_T_270_1ff5b, base_hash_value_T_270_3352d,
    base_hash_value_T_270_5c7e9, base_hash_value_T_270_79f5f, base_hash_value_T_270_7d3e5, base_hash_value_T_270_81d91,
    base_hash_value_T_270_96855, base_hash_value_T_270_968d9, base_hash_value_T_270_98b81, base_hash_value_T_270_a80ad,
    base_hash_value_T_270_ae78d, bit_equal_to_f32, bit_equal_to_f64, bit_equal_to_i16, bit_equal_to_i32,
    bit_equal_to_i64, bit_equal_to_i8, bit_equal_to_isize, bit_equal_to_u16, bit_equal_to_u32, bit_equal_to_u64,
    bit_equal_to_u8, bit_equal_to_usize, bit_hash_f32, bit_hash_f64, bit_hash_i16, bit_hash_i32, bit_hash_i64,
    bit_hash_i8, bit_hash_isize, bit_hash_u16, bit_hash_u32, bit_hash_u64, bit_hash_u8, bit_hash_usize, hash,
    hash_span_const_Foo, hash_span_const_f32, hash_span_const_f64, hash_span_const_i16, hash_span_const_i32,
    hash_span_const_i64, hash_span_const_i8, hash_span_const_isize, hash_span_const_u16, hash_span_const_u32,
    hash_span_const_u64, hash_span_const_u8, hash_span_const_usize, hash_span_f32_0, hash_span_f64_0, hash_span_i16_0,
    hash_span_i32_0, hash_span_i64_0, hash_span_i8_0, hash_span_isize_0, hash_span_u16_0, hash_span_u32_0,
    hash_span_u64_0, hash_span_u8_0, hash_span_usize_0, hash_value_f32, hash_value_f64, hash_value_i16, hash_value_i32,
    hash_value_i64, hash_value_isize, hash_value_u16, hash_value_u32, hash_value_u64, hash_value_u8, hash_value_usize,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::flags::flags::v8_flags;
use crate::test_::unittests::copies::src::base::hashing::{
    hash_combine_i32_f64, hash_range_Foo_ptr, hash_range_f32_ptr, hash_range_f64_ptr, hash_range_i16_ptr,
    hash_range_i32_ptr, hash_range_i64_ptr, hash_range_i8_ptr, hash_range_isize_ptr, hash_range_u16_ptr,
    hash_range_u32_ptr, hash_range_u64_ptr, hash_range_u8_ptr, hash_range_usize_ptr,
    hash_value_const_Foo_18446744073709551615, hash_value_const_f32_128, hash_value_const_f32_18446744073709551615,
    hash_value_const_f64_128, hash_value_const_f64_18446744073709551615, hash_value_const_i16_128,
    hash_value_const_i16_18446744073709551615, hash_value_const_i32_128, hash_value_const_i32_18446744073709551615,
    hash_value_const_i64_128, hash_value_const_i64_18446744073709551615, hash_value_const_i8_128,
    hash_value_const_i8_18446744073709551615, hash_value_const_isize_128, hash_value_const_isize_18446744073709551615,
    hash_value_const_u16_128, hash_value_const_u16_18446744073709551615, hash_value_const_u32_128,
    hash_value_const_u32_18446744073709551615, hash_value_const_u64_128, hash_value_const_u64_18446744073709551615,
    hash_value_const_u8_128, hash_value_const_u8_18446744073709551615, hash_value_const_usize_128,
    hash_value_const_usize_18446744073709551615, hash_value_f32_128, hash_value_f32_18446744073709551615,
    hash_value_f64_128, hash_value_f64_18446744073709551615, hash_value_i16_128, hash_value_i16_18446744073709551615,
    hash_value_i32_128, hash_value_i32_18446744073709551615, hash_value_i64_128, hash_value_i64_18446744073709551615,
    hash_value_i8_128, hash_value_i8_18446744073709551615, hash_value_isize_128, hash_value_isize_18446744073709551615,
    hash_value_u16_128, hash_value_u16_18446744073709551615, hash_value_u32_128, hash_value_u32_18446744073709551615,
    hash_value_u64_128, hash_value_u64_18446744073709551615, hash_value_u8_128, hash_value_u8_18446744073709551615,
    hash_value_usize_128, hash_value_usize_18446744073709551615,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_usize_usize, internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GenerateNames_65fa;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, internal_TypeParameterizedTest_97c4b,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types_i8_u8_i16_u16_425d;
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
        let h = rt::room!(hash<bool>);
        let h1 = rt::room!(hash<bool>);
        let h2 = rt::room!(hash<bool>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h1(true)".as_ptr(),
                c"h2(true)".as_ptr(),
                &h1.call_bool_ref(true),
                &h2.call_bool_ref(true),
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
                &h1.call_bool_ref(false),
                &h2.call_bool_ref(false),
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
                &h.call_bool_ref(true),
                &h.call_bool_ref(false),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ca2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashBool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_7ca2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_HashBool_Test>>(TestFactoryImpl::<
                    HashingTest_HashBool_Test,
                >::internal_new_c2227(
                ));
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
        let h = rt::room!(hash<f32>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h(0.0f)".as_ptr(),
                c"h(-0.0f)".as_ptr(),
                &h.call_f32_ref(0.0),
                &h.call_f32_ref(-0.0),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashFloatZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_33ac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_HashFloatZero_Test>>(TestFactoryImpl::<
                    HashingTest_HashFloatZero_Test,
                >::internal_new_6a7f8(
                ));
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
        let h = rt::room!(hash<f64>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"h(0.0)".as_ptr(),
                c"h(-0.0)".as_ptr(),
                &h.call_f64_ref(0.0),
                &h.call_f64_ref(-0.0),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c521);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashDoubleZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            unique_ptr_c521::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_HashDoubleZero_Test>>(TestFactoryImpl::<
                    HashingTest_HashDoubleZero_Test,
                >::internal_new_8001d(
                ));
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
pub struct HashingTest<T> {
    pub base: Test,
    pub rng_: RandomNumberGenerator,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_vtable<T> {
    pub destroy: unsafe fn(*mut HashingTest<T>),
    pub delete: unsafe fn(*mut HashingTest<T>),
    pub SetUp: unsafe fn(*mut HashingTest<T>),
    pub TearDown: unsafe fn(*mut HashingTest<T>),
    pub TestBody: unsafe fn(*mut HashingTest<T>),
    pub Setup: unsafe fn(*mut HashingTest<T>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static HashingTest_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<f64> {
        destroy: HashingTest::<f64>::base_dtor_82a2f,
        delete: |p0| unsafe {
            HashingTest::<f64>::base_dtor_82a2f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<f32> {
        destroy: HashingTest::<f32>::base_dtor_da4b3,
        delete: |p0| unsafe {
            HashingTest::<f32>::base_dtor_da4b3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<i32> {
        destroy: HashingTest::<i32>::base_dtor_dd4c3,
        delete: |p0| unsafe {
            HashingTest::<i32>::base_dtor_dd4c3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<i64> {
        destroy: HashingTest::<i64>::base_dtor_f5cd4,
        delete: |p0| unsafe {
            HashingTest::<i64>::base_dtor_f5cd4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_isize_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_vtable::<isize> {
            destroy: HashingTest::<isize>::base_dtor_29668,
            delete: |p0| unsafe {
                HashingTest::<isize>::base_dtor_29668(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HashingTest_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<i16> {
        destroy: HashingTest::<i16>::base_dtor_5abfe,
        delete: |p0| unsafe {
            HashingTest::<i16>::base_dtor_5abfe(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<i8> {
        destroy: HashingTest::<i8>::base_dtor_4da6d,
        delete: |p0| unsafe {
            HashingTest::<i8>::base_dtor_4da6d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<u8> {
        destroy: HashingTest::<u8>::base_dtor_a0572,
        delete: |p0| unsafe {
            HashingTest::<u8>::base_dtor_a0572(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<u32> {
        destroy: HashingTest::<u32>::base_dtor_77234,
        delete: |p0| unsafe {
            HashingTest::<u32>::base_dtor_77234(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<u64> {
        destroy: HashingTest::<u64>::base_dtor_3cb13,
        delete: |p0| unsafe {
            HashingTest::<u64>::base_dtor_3cb13(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HashingTest_usize_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_vtable::<usize> {
            destroy: HashingTest::<usize>::base_dtor_7f2a9,
            delete: |p0| unsafe {
                HashingTest::<usize>::base_dtor_7f2a9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HashingTest_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_vtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_vtable::<u16> {
        destroy: HashingTest::<u16>::base_dtor_a7c29,
        delete: |p0| unsafe {
            HashingTest::<u16>::base_dtor_a7c29(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest<f64> {
    #[inline]
    pub unsafe fn base_ctor_32d0d(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_f64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_82a2f(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<f32> {
    #[inline]
    pub unsafe fn base_ctor_d4f2f(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_f32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_da4b3(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<i32> {
    #[inline]
    pub unsafe fn base_ctor_c4167(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_dd4c3(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<i64> {
    #[inline]
    pub unsafe fn base_ctor_fda0d(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_f5cd4(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<isize> {
    #[inline]
    pub unsafe fn base_ctor_e4aff(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_isize_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_29668(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<i16> {
    #[inline]
    pub unsafe fn base_ctor_89478(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_5abfe(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<i8> {
    #[inline]
    pub unsafe fn base_ctor_11ed4(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_i8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_4da6d(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<u8> {
    #[inline]
    pub unsafe fn base_ctor_63847(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_a0572(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<u32> {
    #[inline]
    pub unsafe fn base_ctor_b9960(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_77234(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<u64> {
    #[inline]
    pub unsafe fn base_ctor_eeec7(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_3cb13(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<usize> {
    #[inline]
    pub unsafe fn base_ctor_7c7ab(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_usize_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_7f2a9(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl HashingTest<u16> {
    #[inline]
    pub unsafe fn base_ctor_25591(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HashingTest_u16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::ctor_isize(
            &raw mut (*this).rng_,
            GetRandomSeedFromFlag((*v8_flags.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn base_dtor_a7c29(this: *mut Self) { Test::dtor(this as *mut Test); }
}

impl<T: Copy> HashingTest<T> {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_EqualToImpliesSameHashCode_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut HashingTest_EqualToImpliesSameHashCode_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<f64> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<f64>::base_dtor_027d9,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<f64>::base_dtor_027d9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<f64>::base_TestBody_d7ee5,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_0524f(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_d7ee5(this: *mut Self) {
        let h = rt::room!(hash<f64>);
        let e = rt::room!(__Cr_equal_to_7c429<f64>);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_f64_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_f64_ref(v1),
                                                    &h.call_f64_ref(v2),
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
    pub unsafe fn base_dtor_027d9(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<f32> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<f32>::base_dtor_c6267,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<f32>::base_dtor_c6267(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<f32>::base_TestBody_6c4be,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_0d7a6(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_6c4be(this: *mut Self) {
        let h = rt::room!(hash<f32>);
        let e = rt::room!(__Cr_equal_to_7c429<f32>);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_f32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_f32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_f32_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_f32_ref(v1),
                                                    &h.call_f32_ref(v2),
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
    pub unsafe fn base_dtor_c6267(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<i32> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<i32>::base_dtor_9c630,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<i32>::base_dtor_9c630(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<i32>::base_TestBody_e6c53,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_2b6b2(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_e6c53(this: *mut Self) {
        let h = rt::room!(hash<i32>);
        let e = rt::room!(__Cr_equal_to_7c429<i32>);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.__Cr_call_T_T_const_d51b9(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_i32_ref(v1),
                                                    &h.call_i32_ref(v2),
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
    pub unsafe fn base_dtor_9c630(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<i64> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<i64>::base_dtor_b761e,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<i64>::base_dtor_b761e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<i64>::base_TestBody_9622d,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_c8c17(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_9622d(this: *mut Self) {
        let h = rt::room!(hash<i64>);
        let e = rt::room!(__Cr_equal_to_7c429<i64>);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_i64_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_i64_ref(v1),
                                                    &h.call_i64_ref(v2),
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
    pub unsafe fn base_dtor_b761e(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<isize> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<isize>::base_dtor_6d97b,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<isize>::base_dtor_6d97b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<isize>::base_TestBody_fa325,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_47233(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_fa325(this: *mut Self) {
        let h = rt::room!(hash<isize>);
        let e = rt::room!(__Cr_equal_to_7c429<isize>);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_isize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_isize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_isize_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_isize_ref(v1),
                                                    &h.call_isize_ref(v2),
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
    pub unsafe fn base_dtor_6d97b(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<i16> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<i16>::base_dtor_65dbb,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<i16>::base_dtor_65dbb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<i16>::base_TestBody_04507,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_8659a(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_04507(this: *mut Self) {
        let h = rt::room!(hash<i16>);
        let e = rt::room!(__Cr_equal_to_7c429<i16>);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_i16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_i16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_i16_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_i16_ref(v1),
                                                    &h.call_i16_ref(v2),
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
    pub unsafe fn base_dtor_65dbb(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<i8> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<i8>::base_dtor_d65e7,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<i8>::base_dtor_d65e7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<i8>::base_TestBody_0d8a0,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_4803e(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_0d8a0(this: *mut Self) {
        let h = rt::room!(hash<i8>);
        let e = rt::room!(__Cr_equal_to_7c429<i8>);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_i8_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.base_call_i8_ref_const_8d0f3(v1),
                                                    &h.base_call_i8_ref_const_8d0f3(v2),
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
    pub unsafe fn base_dtor_d65e7(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<u8> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<u8>::base_dtor_fff69,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<u8>::base_dtor_fff69(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<u8>::base_TestBody_79c18,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_dde8d(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_79c18(this: *mut Self) {
        let h = rt::room!(hash<u8>);
        let e = rt::room!(__Cr_equal_to_7c429<u8>);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u8(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.__Cr_call_T_T_const_d76db(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_u8_ref(v1),
                                                    &h.call_u8_ref(v2),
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
    pub unsafe fn base_dtor_fff69(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<u32> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<u32>::base_dtor_8b980,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<u32>::base_dtor_8b980(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<u32>::base_TestBody_1d9da,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_49305(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_1d9da(this: *mut Self) {
        let h = rt::room!(hash<u32>);
        let e = rt::room!(__Cr_equal_to_7c429<u32>);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.__Cr_call_T_T_const_93df7(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_u32_ref(v1),
                                                    &h.call_u32_ref(v2),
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
    pub unsafe fn base_dtor_8b980(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<u64> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<u64>::base_dtor_2c8df,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<u64>::base_dtor_2c8df(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<u64>::base_TestBody_1c8fd,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_e4674(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_1c8fd(this: *mut Self) {
        let h = rt::room!(hash<u64>);
        let e = rt::room!(__Cr_equal_to_7c429<u64>);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_u64_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_u64_ref(v1),
                                                    &h.call_u64_ref(v2),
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
    pub unsafe fn base_dtor_2c8df(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<usize> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<usize>::base_dtor_7763b,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<usize>::base_dtor_7763b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<usize>::base_TestBody_63108,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_1235a(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_63108(this: *mut Self) {
        let h = rt::room!(hash<usize>);
        let e = rt::room!(__Cr_equal_to_7c429<usize>);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_usize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.call_usize_ref(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_usize_ref(v1),
                                                    &h.call_usize_ref(v2),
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
    pub unsafe fn base_dtor_7763b(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_EqualToImpliesSameHashCode_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_EqualToImpliesSameHashCode_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_EqualToImpliesSameHashCode_Test_vtable::<u16> {
        destroy: HashingTest_EqualToImpliesSameHashCode_Test::<u16>::base_dtor_20f57,
        delete: |p0| unsafe {
            HashingTest_EqualToImpliesSameHashCode_Test::<u16>::base_dtor_20f57(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_EqualToImpliesSameHashCode_Test::<u16>::base_TestBody_a7bef,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_EqualToImpliesSameHashCode_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_86d83(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HashingTest_EqualToImpliesSameHashCode_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_a7bef(this: *mut Self) {
        let h = rt::room!(hash<u16>);
        let e = rt::room!(__Cr_equal_to_7c429<u16>);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_74, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_74,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::op_shl_u16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_74 = rt::guard(gtest_trace_74);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_75, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_75,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::op_shl_u16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_75 = rt::guard(gtest_trace_75);
                                    while !v2_done {
                                        if e.__Cr_call_T_T_const_638f9(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_u16_ref(v1),
                                                    &h.call_u16_ref(v2),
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
    pub unsafe fn base_dtor_20f57(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_EqualToImpliesSameHashCode_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_EqualToImpliesSameHashCode_registered_() {
    *gtest_HashingTest_EqualToImpliesSameHashCode_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_3bd2e(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 69);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"EqualToImpliesSameHashCode".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashEqualsHashValue_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut HashingTest_HashEqualsHashValue_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_HashEqualsHashValue_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<f64> {
        destroy: HashingTest_HashEqualsHashValue_Test::<f64>::base_dtor_b98b3,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<f64>::base_dtor_b98b3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<f64>::base_TestBody_43797,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_35d16(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_43797(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            let h = rt::room!(hash<f64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_f64_ref(v),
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
    pub unsafe fn base_dtor_b98b3(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<f32> {
        destroy: HashingTest_HashEqualsHashValue_Test::<f32>::base_dtor_37b3f,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<f32>::base_dtor_37b3f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<f32>::base_TestBody_c89a7,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_6ad51(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c89a7(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            let h = rt::room!(hash<f32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_f32_ref(v),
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
    pub unsafe fn base_dtor_37b3f(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<i32> {
        destroy: HashingTest_HashEqualsHashValue_Test::<i32>::base_dtor_23082,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<i32>::base_dtor_23082(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<i32>::base_TestBody_a402e,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_59c78(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_a402e(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            let h = rt::room!(hash<i32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_i32_ref(v),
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
    pub unsafe fn base_dtor_23082(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<i64> {
        destroy: HashingTest_HashEqualsHashValue_Test::<i64>::base_dtor_958c4,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<i64>::base_dtor_958c4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<i64>::base_TestBody_c3cab,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_b552c(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c3cab(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            let h = rt::room!(hash<i64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_i64_ref(v),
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
    pub unsafe fn base_dtor_958c4(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<isize> {
        destroy: HashingTest_HashEqualsHashValue_Test::<isize>::base_dtor_02bf3,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<isize>::base_dtor_02bf3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<isize>::base_TestBody_37c80,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_d384f(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_37c80(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            let h = rt::room!(hash<isize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_isize_ref(v),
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
    pub unsafe fn base_dtor_02bf3(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<i16> {
        destroy: HashingTest_HashEqualsHashValue_Test::<i16>::base_dtor_547f8,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<i16>::base_dtor_547f8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<i16>::base_TestBody_97f8d,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_90fb2(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_97f8d(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            let h = rt::room!(hash<i16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_i16_ref(v),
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
    pub unsafe fn base_dtor_547f8(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<i8> {
        destroy: HashingTest_HashEqualsHashValue_Test::<i8>::base_dtor_287ae,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<i8>::base_dtor_287ae(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<i8>::base_TestBody_452f1,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_bb2c4(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_452f1(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            let h = rt::room!(hash<i8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.base_call_i8_ref_const_8d0f3(v),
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
    pub unsafe fn base_dtor_287ae(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_HashEqualsHashValue_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<u8> {
        destroy: HashingTest_HashEqualsHashValue_Test::<u8>::base_dtor_774aa,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<u8>::base_dtor_774aa(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<u8>::base_TestBody_831fd,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_9c284(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_831fd(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            let h = rt::room!(hash<u8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_u8_ref(v),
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
    pub unsafe fn base_dtor_774aa(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_HashEqualsHashValue_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<u32> {
        destroy: HashingTest_HashEqualsHashValue_Test::<u32>::base_dtor_a13e6,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<u32>::base_dtor_a13e6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<u32>::base_TestBody_a2391,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_07ad7(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_a2391(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            let h = rt::room!(hash<u32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_u32_ref(v),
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
    pub unsafe fn base_dtor_a13e6(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<u64> {
        destroy: HashingTest_HashEqualsHashValue_Test::<u64>::base_dtor_13966,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<u64>::base_dtor_13966(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<u64>::base_TestBody_9e442,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_cf750(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_9e442(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            let h = rt::room!(hash<u64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_u64_ref(v),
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
    pub unsafe fn base_dtor_13966(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<usize> {
        destroy: HashingTest_HashEqualsHashValue_Test::<usize>::base_dtor_2b69e,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<usize>::base_dtor_2b69e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<usize>::base_TestBody_0b1c1,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_be85b(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_0b1c1(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            let h = rt::room!(hash<usize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_usize_ref(v),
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
    pub unsafe fn base_dtor_2b69e(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_HashEqualsHashValue_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashEqualsHashValue_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashEqualsHashValue_Test_vtable::<u16> {
        destroy: HashingTest_HashEqualsHashValue_Test::<u16>::base_dtor_6f07e,
        delete: |p0| unsafe {
            HashingTest_HashEqualsHashValue_Test::<u16>::base_dtor_6f07e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashEqualsHashValue_Test::<u16>::base_TestBody_3e889,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashEqualsHashValue_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_7eb67(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashEqualsHashValue_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_3e889(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            let h = rt::room!(hash<u16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_u16_ref(v),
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
    pub unsafe fn base_dtor_6f07e(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_HashEqualsHashValue_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashEqualsHashValue_registered_() {
    *gtest_HashingTest_HashEqualsHashValue_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_d3b31(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 83);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"HashEqualsHashValue".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsStateless_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>),
    pub Setup:
        unsafe fn(*mut HashingTest_HashIsStateless_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_HashIsStateless_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<f64> {
        destroy: HashingTest_HashIsStateless_Test::<f64>::base_dtor_07a27,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<f64>::base_dtor_07a27(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<f64>::base_TestBody_e9068,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_58992(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_e9068(this: *mut Self) {
        let h1 = rt::room!(hash<f64>);
        let h2 = rt::room!(hash<f64>);
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_f64_ref(v),
                    &h2.call_f64_ref(v),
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
    pub unsafe fn base_dtor_07a27(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_HashIsStateless_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<f32> {
        destroy: HashingTest_HashIsStateless_Test::<f32>::base_dtor_7bba1,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<f32>::base_dtor_7bba1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<f32>::base_TestBody_a236a,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_c5955(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_a236a(this: *mut Self) {
        let h1 = rt::room!(hash<f32>);
        let h2 = rt::room!(hash<f32>);
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_f32_ref(v),
                    &h2.call_f32_ref(v),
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
    pub unsafe fn base_dtor_7bba1(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_HashIsStateless_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<i32> {
        destroy: HashingTest_HashIsStateless_Test::<i32>::base_dtor_267d0,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<i32>::base_dtor_267d0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<i32>::base_TestBody_6fa85,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_6fd84(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_6fa85(this: *mut Self) {
        let h1 = rt::room!(hash<i32>);
        let h2 = rt::room!(hash<i32>);
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_i32_ref(v),
                    &h2.call_i32_ref(v),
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
    pub unsafe fn base_dtor_267d0(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_HashIsStateless_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<i64> {
        destroy: HashingTest_HashIsStateless_Test::<i64>::base_dtor_c5aef,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<i64>::base_dtor_c5aef(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<i64>::base_TestBody_4b212,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_658fa(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_4b212(this: *mut Self) {
        let h1 = rt::room!(hash<i64>);
        let h2 = rt::room!(hash<i64>);
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_i64_ref(v),
                    &h2.call_i64_ref(v),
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
    pub unsafe fn base_dtor_c5aef(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_HashIsStateless_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<isize> {
        destroy: HashingTest_HashIsStateless_Test::<isize>::base_dtor_e5205,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<isize>::base_dtor_e5205(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<isize>::base_TestBody_e4fcf,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_ddc6b(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_e4fcf(this: *mut Self) {
        let h1 = rt::room!(hash<isize>);
        let h2 = rt::room!(hash<isize>);
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_isize_ref(v),
                    &h2.call_isize_ref(v),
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
    pub unsafe fn base_dtor_e5205(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_HashIsStateless_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<i16> {
        destroy: HashingTest_HashIsStateless_Test::<i16>::base_dtor_2db7c,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<i16>::base_dtor_2db7c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<i16>::base_TestBody_a1c3f,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_d1672(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_a1c3f(this: *mut Self) {
        let h1 = rt::room!(hash<i16>);
        let h2 = rt::room!(hash<i16>);
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_i16_ref(v),
                    &h2.call_i16_ref(v),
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
    pub unsafe fn base_dtor_2db7c(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_HashIsStateless_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<i8> {
        destroy: HashingTest_HashIsStateless_Test::<i8>::base_dtor_75fa3,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<i8>::base_dtor_75fa3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<i8>::base_TestBody_77b3a,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_5223e(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_77b3a(this: *mut Self) {
        let h1 = rt::room!(hash<i8>);
        let h2 = rt::room!(hash<i8>);
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.base_call_i8_ref_const_8d0f3(v),
                    &h2.base_call_i8_ref_const_8d0f3(v),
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
    pub unsafe fn base_dtor_75fa3(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_HashIsStateless_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<u8> {
        destroy: HashingTest_HashIsStateless_Test::<u8>::base_dtor_ef6cd,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<u8>::base_dtor_ef6cd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<u8>::base_TestBody_6df60,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_9f830(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_6df60(this: *mut Self) {
        let h1 = rt::room!(hash<u8>);
        let h2 = rt::room!(hash<u8>);
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_u8_ref(v),
                    &h2.call_u8_ref(v),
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
    pub unsafe fn base_dtor_ef6cd(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_HashIsStateless_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<u32> {
        destroy: HashingTest_HashIsStateless_Test::<u32>::base_dtor_c767a,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<u32>::base_dtor_c767a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<u32>::base_TestBody_59e5c,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_390fa(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_59e5c(this: *mut Self) {
        let h1 = rt::room!(hash<u32>);
        let h2 = rt::room!(hash<u32>);
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_u32_ref(v),
                    &h2.call_u32_ref(v),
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
    pub unsafe fn base_dtor_c767a(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_HashIsStateless_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<u64> {
        destroy: HashingTest_HashIsStateless_Test::<u64>::base_dtor_bc282,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<u64>::base_dtor_bc282(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<u64>::base_TestBody_30c81,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_c9541(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_30c81(this: *mut Self) {
        let h1 = rt::room!(hash<u64>);
        let h2 = rt::room!(hash<u64>);
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_u64_ref(v),
                    &h2.call_u64_ref(v),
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
    pub unsafe fn base_dtor_bc282(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_HashIsStateless_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<usize> {
        destroy: HashingTest_HashIsStateless_Test::<usize>::base_dtor_2cc9a,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<usize>::base_dtor_2cc9a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<usize>::base_TestBody_b655d,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_13dd6(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_b655d(this: *mut Self) {
        let h1 = rt::room!(hash<usize>);
        let h2 = rt::room!(hash<usize>);
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_usize_ref(v),
                    &h2.call_usize_ref(v),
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
    pub unsafe fn base_dtor_2cc9a(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_HashIsStateless_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsStateless_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsStateless_Test_vtable::<u16> {
        destroy: HashingTest_HashIsStateless_Test::<u16>::base_dtor_5d315,
        delete: |p0| unsafe {
            HashingTest_HashIsStateless_Test::<u16>::base_dtor_5d315(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsStateless_Test::<u16>::base_TestBody_83092,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsStateless_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_38263(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsStateless_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_83092(this: *mut Self) {
        let h1 = rt::room!(hash<u16>);
        let h2 = rt::room!(hash<u16>);
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_u16_ref(v),
                    &h2.call_u16_ref(v),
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
    pub unsafe fn base_dtor_5d315(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_HashIsStateless_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashIsStateless_registered_() {
    *gtest_HashingTest_HashIsStateless_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_4e0f8(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 92);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"HashIsStateless".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashIsOkish_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>),
    pub Setup:
        unsafe fn(*mut HashingTest_HashIsOkish_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_HashIsOkish_Test_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<f64> {
            destroy: HashingTest_HashIsOkish_Test::<f64>::base_dtor_5edbb,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<f64>::base_dtor_5edbb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<f64>::base_TestBody_82bf4,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_2fe6a(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_82bf4(this: *mut Self) {
        rt::local!(vs, set_f64);
        set_f64::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            set_f64::insert_f64_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_f64::__Cr_begin_23251::<__Cr___tree_node_c55ed<f64, f64>>(vs);
        let end_1 = set_f64::__Cr_end_f4c17::<__Cr___tree_node_c55ed<f64, f64>>(vs);
        while __Cr_op_ne_T_T_76893::<f64, __Cr___tree_node_c55ed<f64, f64>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_f64_282d::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let h = rt::room!(hash<f64>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_f64_ref(*v));
            }
            __tree_const_iterator_f64_282d::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_f64::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_5edbb(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_HashIsOkish_Test_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<f32> {
            destroy: HashingTest_HashIsOkish_Test::<f32>::base_dtor_4148b,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<f32>::base_dtor_4148b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<f32>::base_TestBody_06ac8,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_9e1a4(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_06ac8(this: *mut Self) {
        rt::local!(vs, set_f32);
        set_f32::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            set_f32::insert_f32_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_f32::__Cr_begin_23251::<__Cr___tree_node_51565<f32>>(vs);
        let end_1 = set_f32::__Cr_end_f4c17::<__Cr___tree_node_51565<f32>>(vs);
        while __Cr_op_ne_T_T_76893::<f32, __Cr___tree_node_51565<f32>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_f32_d918::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<f32>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_f32_ref(*v));
            }
            __tree_const_iterator_f32_d918::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_f32::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_4148b(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_HashIsOkish_Test_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<i32> {
            destroy: HashingTest_HashIsOkish_Test::<i32>::base_dtor_e4c94,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<i32>::base_dtor_e4c94(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<i32>::base_TestBody_63158,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_047da(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_63158(this: *mut Self) {
        rt::local!(vs, set_i32);
        set_i32::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            set_i32::__Cr_insert_i32_ref_4ba5f(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_i32::__Cr_begin_23251::<__Cr___tree_node_51565<i32>>(vs);
        let end_1 = set_i32::__Cr_end_f4c17::<__Cr___tree_node_51565<i32>>(vs);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<i32>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_i32_ref(*v));
            }
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i32::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_e4c94(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_HashIsOkish_Test_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<i64> {
            destroy: HashingTest_HashIsOkish_Test::<i64>::base_dtor_34834,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<i64>::base_dtor_34834(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<i64>::base_TestBody_1eeb1,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_17984(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_1eeb1(this: *mut Self) {
        rt::local!(vs, set_i64);
        set_i64::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            set_i64::insert_i64_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_i64::__Cr_begin_23251::<__Cr___tree_node_c55ed<i64, i64>>(vs);
        let end_1 = set_i64::__Cr_end_f4c17::<__Cr___tree_node_c55ed<i64, i64>>(vs);
        while __Cr_op_ne_T_T_76893::<i64, __Cr___tree_node_c55ed<i64, i64>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_i64_5b45::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let h = rt::room!(hash<i64>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_i64_ref(*v));
            }
            __tree_const_iterator_i64_5b45::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i64::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_34834(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_HashIsOkish_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsOkish_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsOkish_Test_vtable::<isize> {
        destroy: HashingTest_HashIsOkish_Test::<isize>::base_dtor_3b19a,
        delete: |p0| unsafe {
            HashingTest_HashIsOkish_Test::<isize>::base_dtor_3b19a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsOkish_Test::<isize>::base_TestBody_f098b,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsOkish_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_82898(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_f098b(this: *mut Self) {
        rt::local!(vs, set_isize);
        set_isize::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            set_isize::__Cr_insert_isize_ref_68fd4(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_isize::__Cr_begin_23251::<__Cr___tree_node_c55ed<isize, isize>>(vs);
        let end_1 = set_isize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<isize, isize>>(vs);
        while __Cr_op_ne_T_T_76893::<isize, __Cr___tree_node_c55ed<isize, isize>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_isize_503c::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let h = rt::room!(hash<isize>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_isize_ref(*v));
            }
            __tree_const_iterator_isize_503c::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_isize::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_3b19a(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_HashIsOkish_Test_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<i16> {
            destroy: HashingTest_HashIsOkish_Test::<i16>::base_dtor_40d4f,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<i16>::base_dtor_40d4f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<i16>::base_TestBody_338e5,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_7f0cf(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_338e5(this: *mut Self) {
        rt::local!(vs, set_i16);
        set_i16::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            set_i16::insert_i16_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_i16::__Cr_begin_23251::<__Cr___tree_node_51565<i16>>(vs);
        let end_1 = set_i16::__Cr_end_f4c17::<__Cr___tree_node_51565<i16>>(vs);
        while __Cr_op_ne_T_T_76893::<i16, __Cr___tree_node_51565<i16>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_i16_f842::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<i16>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_i16_ref(*v));
            }
            __tree_const_iterator_i16_f842::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i16::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_40d4f(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_HashIsOkish_Test_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<i8> {
            destroy: HashingTest_HashIsOkish_Test::<i8>::base_dtor_e2222,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<i8>::base_dtor_e2222(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<i8>::base_TestBody_d5f97,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_35bea(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_d5f97(this: *mut Self) {
        rt::local!(vs, set_i8);
        set_i8::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            set_i8::insert_i8_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_i8::__Cr_begin_23251::<__Cr___tree_node_51565<i8>>(vs);
        let end_1 = set_i8::__Cr_end_f4c17::<__Cr___tree_node_51565<i8>>(vs);
        while __Cr_op_ne_T_T_76893::<i8, __Cr___tree_node_51565<i8>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_i8_db20::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<i8>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.base_call_i8_ref_const_8d0f3(*v));
            }
            __tree_const_iterator_i8_db20::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_i8::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_e2222(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_HashIsOkish_Test_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<u8> {
            destroy: HashingTest_HashIsOkish_Test::<u8>::base_dtor_f1853,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<u8>::base_dtor_f1853(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<u8>::base_TestBody_2d940,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_58666(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_2d940(this: *mut Self) {
        rt::local!(vs, set_u8);
        set_u8::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            set_u8::insert_u8_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_u8::__Cr_begin_23251::<__Cr___tree_node_51565<u8>>(vs);
        let end_1 = set_u8::__Cr_end_f4c17::<__Cr___tree_node_51565<u8>>(vs);
        while __Cr_op_ne_T_T_76893::<u8, __Cr___tree_node_51565<u8>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<u8>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_u8_ref(*v));
            }
            __tree_const_iterator_u8_7503::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u8::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_f1853(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_HashIsOkish_Test_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<u32> {
            destroy: HashingTest_HashIsOkish_Test::<u32>::base_dtor_818bb,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<u32>::base_dtor_818bb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<u32>::base_TestBody_ab81c,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_58d2e(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_ab81c(this: *mut Self) {
        rt::local!(vs, set_u32);
        set_u32::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            set_u32::__Cr_insert_u32_ref_cc683(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_u32::__Cr_begin_23251::<__Cr___tree_node_51565<u32>>(vs);
        let end_1 = set_u32::__Cr_end_f4c17::<__Cr___tree_node_51565<u32>>(vs);
        while __Cr_op_ne_T_T_76893::<u32, __Cr___tree_node_51565<u32>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_u32_9018::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<u32>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_u32_ref(*v));
            }
            __tree_const_iterator_u32_9018::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u32::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_818bb(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_HashIsOkish_Test_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<u64> {
            destroy: HashingTest_HashIsOkish_Test::<u64>::base_dtor_fff9c,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<u64>::base_dtor_fff9c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<u64>::base_TestBody_7d3e0,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_5cf08(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_7d3e0(this: *mut Self) {
        rt::local!(vs, set_u64);
        set_u64::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            set_u64::insert_u64_ref(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_u64::__Cr_begin_23251::<__Cr___tree_node_c55ed<u64, u64>>(vs);
        let end_1 = set_u64::__Cr_end_f4c17::<__Cr___tree_node_c55ed<u64, u64>>(vs);
        while __Cr_op_ne_T_T_76893::<u64, __Cr___tree_node_c55ed<u64, u64>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_u64_2eff::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let h = rt::room!(hash<u64>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_u64_ref(*v));
            }
            __tree_const_iterator_u64_2eff::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u64::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_fff9c(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_HashIsOkish_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashIsOkish_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashIsOkish_Test_vtable::<usize> {
        destroy: HashingTest_HashIsOkish_Test::<usize>::base_dtor_fb984,
        delete: |p0| unsafe {
            HashingTest_HashIsOkish_Test::<usize>::base_dtor_fb984(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashIsOkish_Test::<usize>::base_TestBody_46310,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashIsOkish_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_0b37a(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_46310(this: *mut Self) {
        rt::local!(vs, set_usize);
        set_usize::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            set_usize::__Cr_insert_usize_ref_aaf95(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_usize::__Cr_begin_23251::<__Cr___tree_node_c55ed<usize, usize>>(vs);
        let end_1 = set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(vs);
        while __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                let h = rt::room!(hash<usize>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_usize_ref(*v));
            }
            __tree_const_iterator_usize_1501::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_usize::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_fb984(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_HashIsOkish_Test_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_HashIsOkish_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_HashIsOkish_Test_vtable::<u16> {
            destroy: HashingTest_HashIsOkish_Test::<u16>::base_dtor_4d675,
            delete: |p0| unsafe {
                HashingTest_HashIsOkish_Test::<u16>::base_dtor_4d675(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_HashIsOkish_Test::<u16>::base_TestBody_ce6ea,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_HashIsOkish_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_6dba5(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = &raw const HashingTest_HashIsOkish_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_ce6ea(this: *mut Self) {
        rt::local!(vs, set_u16);
        set_u16::ctor(vs);
        let _vs = rt::guard(vs);
        for _ in 0..128usize {
            let mut v: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            set_u16::__Cr_insert_u16_ref_8f0e5(vs, &raw const v);
        }
        rt::local!(hs, set_usize);
        set_usize::ctor(hs);
        let _hs = rt::guard(hs);
        let mut begin_1 = set_u16::__Cr_begin_23251::<__Cr___tree_node_51565<u16>>(vs);
        let end_1 = set_u16::__Cr_end_f4c17::<__Cr___tree_node_51565<u16>>(vs);
        while __Cr_op_ne_T_T_76893::<u16, __Cr___tree_node_51565<u16>>(begin_1, end_1) {
            {
                let mut v = __tree_const_iterator_u16_c121::__Cr_op_deref_const_d92db(&raw const begin_1);
                let h = rt::room!(hash<u16>);
                set_usize::__Cr_insert_usize_ref_5b593(hs, &mut h.call_u16_ref(*v));
            }
            __tree_const_iterator_u16_c121::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"vs.size() / 4u".as_ptr(),
                c"hs.size()".as_ptr(),
                &(set_u16::__Cr_size_const_35003(vs) / 4),
                &set_usize::__Cr_size_const_35003(hs),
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
    pub unsafe fn base_dtor_4d675(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_HashIsOkish_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashIsOkish_registered_() {
    *gtest_HashingTest_HashIsOkish_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_ce4b8(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 101);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"HashIsOkish".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashValueArrayUsesHashRange_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut HashingTest_HashValueArrayUsesHashRange_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<f64> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<f64>::base_dtor_dd4d8,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<f64>::base_dtor_dd4d8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<f64>::base_TestBody_b2946,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_5a8db(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_b2946(this: *mut Self) {
        rt::local!(values, [f64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_f64_ptr(values as *mut f64, (values as *mut f64).add(rt::len(values))),
                &hash_value_f64_128(values),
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
    pub unsafe fn base_dtor_dd4d8(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<f32> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<f32>::base_dtor_d8f84,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<f32>::base_dtor_d8f84(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<f32>::base_TestBody_cb1c8,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_84737(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_cb1c8(this: *mut Self) {
        rt::local!(values, [f32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_f32_ptr(values as *mut f32, (values as *mut f32).add(rt::len(values))),
                &hash_value_f32_128(values),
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
    pub unsafe fn base_dtor_d8f84(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<i32> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<i32>::base_dtor_a82e7,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<i32>::base_dtor_a82e7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<i32>::base_TestBody_bd744,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_123bf(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_bd744(this: *mut Self) {
        rt::local!(values, [i32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i32_ptr(values as *mut i32, (values as *mut i32).add(rt::len(values))),
                &hash_value_i32_128(values),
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
    pub unsafe fn base_dtor_a82e7(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<i64> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<i64>::base_dtor_40595,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<i64>::base_dtor_40595(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<i64>::base_TestBody_9921b,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_3849b(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_9921b(this: *mut Self) {
        rt::local!(values, [i64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i64_ptr(values as *mut i64, (values as *mut i64).add(rt::len(values))),
                &hash_value_i64_128(values),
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
    pub unsafe fn base_dtor_40595(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<isize> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<isize>::base_dtor_c783a,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<isize>::base_dtor_c783a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<isize>::base_TestBody_b633d,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_198be(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_b633d(this: *mut Self) {
        rt::local!(values, [isize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_isize_ptr(values as *mut isize, (values as *mut isize).add(rt::len(values))),
                &hash_value_isize_128(values),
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
    pub unsafe fn base_dtor_c783a(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<i16> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<i16>::base_dtor_72a3f,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<i16>::base_dtor_72a3f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<i16>::base_TestBody_ec1d2,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_1d93b(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_ec1d2(this: *mut Self) {
        rt::local!(values, [i16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i16_ptr(values as *mut i16, (values as *mut i16).add(rt::len(values))),
                &hash_value_i16_128(values),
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
    pub unsafe fn base_dtor_72a3f(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<i8> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<i8>::base_dtor_dd5b3,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<i8>::base_dtor_dd5b3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<i8>::base_TestBody_cf3c2,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_37134(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_cf3c2(this: *mut Self) {
        rt::local!(values, [i8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i8_ptr(values as *mut i8, (values as *mut i8).add(rt::len(values))),
                &hash_value_i8_128(values),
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
    pub unsafe fn base_dtor_dd5b3(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<u8> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<u8>::base_dtor_673b3,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<u8>::base_dtor_673b3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<u8>::base_TestBody_bee9d,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_9fe40(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_bee9d(this: *mut Self) {
        rt::local!(values, [u8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u8_ptr(values as *mut u8, (values as *mut u8).add(rt::len(values))),
                &hash_value_u8_128(values),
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
    pub unsafe fn base_dtor_673b3(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<u32> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<u32>::base_dtor_7ec30,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<u32>::base_dtor_7ec30(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<u32>::base_TestBody_c126e,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_57d93(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c126e(this: *mut Self) {
        rt::local!(values, [u32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u32_ptr(values as *mut u32, (values as *mut u32).add(rt::len(values))),
                &hash_value_u32_128(values),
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
    pub unsafe fn base_dtor_7ec30(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<u64> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<u64>::base_dtor_682c1,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<u64>::base_dtor_682c1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<u64>::base_TestBody_ab582,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_e994a(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_ab582(this: *mut Self) {
        rt::local!(values, [u64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u64_ptr(values as *mut u64, (values as *mut u64).add(rt::len(values))),
                &hash_value_u64_128(values),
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
    pub unsafe fn base_dtor_682c1(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<usize> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<usize>::base_dtor_c759f,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<usize>::base_dtor_c759f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<usize>::base_TestBody_06c1a,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_7ac8e(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_06c1a(this: *mut Self) {
        rt::local!(values, [usize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_usize_ptr(values as *mut usize, (values as *mut usize).add(rt::len(values))),
                &hash_value_usize_128(values),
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
    pub unsafe fn base_dtor_c759f(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_HashValueArrayUsesHashRange_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashValueArrayUsesHashRange_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashValueArrayUsesHashRange_Test_vtable::<u16> {
        destroy: HashingTest_HashValueArrayUsesHashRange_Test::<u16>::base_dtor_e86c0,
        delete: |p0| unsafe {
            HashingTest_HashValueArrayUsesHashRange_Test::<u16>::base_dtor_e86c0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashValueArrayUsesHashRange_Test::<u16>::base_TestBody_85910,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashValueArrayUsesHashRange_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_3e8bb(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashValueArrayUsesHashRange_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_85910(this: *mut Self) {
        rt::local!(values, [u16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u16_ptr(values as *mut u16, (values as *mut u16).add(rt::len(values))),
                &hash_value_u16_128(values),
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
    pub unsafe fn base_dtor_e86c0(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_HashValueArrayUsesHashRange_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashValueArrayUsesHashRange_registered_() {
    *gtest_HashingTest_HashValueArrayUsesHashRange_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_be83b(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 116);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"HashValueArrayUsesHashRange".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_HashSpanUsesHashRange_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut HashingTest_HashSpanUsesHashRange_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_HashSpanUsesHashRange_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<f64> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<f64>::base_dtor_0748e,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<f64>::base_dtor_0748e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<f64>::base_TestBody_d6cb2,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_109e7(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_d6cb2(this: *mut Self) {
        rt::local!(values, [f64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        let expected = hash_range_f64_ptr(values as *mut f64, (values as *mut f64).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<f64>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<f64, *const f64>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<f64>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_f64_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<f64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_f64_ref(dynamic_span),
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
                &hash_span_const_f64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f64_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<f64>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_9c1df(static_span),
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
                &hash::<span_const_f64_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f64_128_ref(const_static_span),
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
                &base_hash_value_T_270_a80ad::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_a3dcf::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<f64>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<f64, *const f64>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<f64, 0>>::new_usize(values as *mut f64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<f64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_f64_ref(empty_dynamic_span),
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
                &hash_span_const_f64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f64_ref(empty_const_dynamic_span),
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
                &hash_span_f64_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_9c1df(empty_static_span),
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
                &base_hash_value_T_270_a80ad::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_a3dcf::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_0748e(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<f32> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<f32>::base_dtor_faceb,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<f32>::base_dtor_faceb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<f32>::base_TestBody_9f1e3,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_c280a(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_9f1e3(this: *mut Self) {
        rt::local!(values, [f32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        let expected = hash_range_f32_ptr(values as *mut f32, (values as *mut f32).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<f32>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<f32, *const f32>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<f32>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_f32_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<f32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_f32_ref(dynamic_span),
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
                &hash_span_const_f32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f32_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<f32>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_b917d(static_span),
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
                &hash::<span_const_f32_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f32_128_ref(const_static_span),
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
                &base_hash_value_T_270_81d91::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_28fbd::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<f32>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<f32, *const f32>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<f32, 0>>::new_usize(values as *mut f32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<f32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_f32_ref(empty_dynamic_span),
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
                &hash_span_const_f32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_f32_ref(empty_const_dynamic_span),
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
                &hash_span_f32_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_b917d(empty_static_span),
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
                &base_hash_value_T_270_81d91::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_28fbd::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_faceb(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<i32> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<i32>::base_dtor_9ca24,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<i32>::base_dtor_9ca24(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<i32>::base_TestBody_0cbf6,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_89254(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_0cbf6(this: *mut Self) {
        rt::local!(values, [i32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        let expected = hash_range_i32_ptr(values as *mut i32, (values as *mut i32).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<i32>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<i32>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_i32_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<i32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i32_ref(dynamic_span),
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
                &hash_span_const_i32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i32_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<i32>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_40a1d(static_span),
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
                &hash::<span_const_i32_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i32_128_ref(const_static_span),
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
                &base_hash_value_T_270_968d9::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_338d5::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<i32>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<i32, *const i32>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<i32, 0>>::new_usize(values as *mut i32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<i32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i32_ref(empty_dynamic_span),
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
                &hash_span_const_i32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i32_ref(empty_const_dynamic_span),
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
                &hash_span_i32_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_40a1d(empty_static_span),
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
                &base_hash_value_T_270_968d9::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_338d5::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_9ca24(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<i64> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<i64>::base_dtor_2f8bf,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<i64>::base_dtor_2f8bf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<i64>::base_TestBody_c8839,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_86f49(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c8839(this: *mut Self) {
        rt::local!(values, [i64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        let expected = hash_range_i64_ptr(values as *mut i64, (values as *mut i64).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<i64>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<i64, *const i64>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<i64>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_i64_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<i64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i64_ref(dynamic_span),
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
                &hash_span_const_i64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i64_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<i64>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_2a21b(static_span),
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
                &hash::<span_const_i64_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i64_128_ref(const_static_span),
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
                &base_hash_value_T_270_ae78d::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_10763::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<i64>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<i64, *const i64>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<i64, 0>>::new_usize(values as *mut i64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<i64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i64_ref(empty_dynamic_span),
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
                &hash_span_const_i64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i64_ref(empty_const_dynamic_span),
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
                &hash_span_i64_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_2a21b(empty_static_span),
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
                &base_hash_value_T_270_ae78d::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_10763::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_2f8bf(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<isize> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<isize>::base_dtor_571de,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<isize>::base_dtor_571de(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<isize>::base_TestBody_67f51,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_82abf(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_67f51(this: *mut Self) {
        rt::local!(values, [isize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        let expected = hash_range_isize_ptr(values as *mut isize, (values as *mut isize).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<isize>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<isize, *const isize>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<isize>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_isize_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<isize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_isize_ref(dynamic_span),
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
                &hash_span_const_isize { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_isize_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<isize>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_7a84b(static_span),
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
                &hash::<span_const_isize_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_isize_128_ref(const_static_span),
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
                &base_hash_value_T_270_5c7e9::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_70c2b::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<isize>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<isize, *const isize>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<isize, 0>>::new_usize(values as *mut isize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<isize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_isize_ref(empty_dynamic_span),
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
                &hash_span_const_isize { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_isize_ref(empty_const_dynamic_span),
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
                &hash_span_isize_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_7a84b(empty_static_span),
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
                &base_hash_value_T_270_5c7e9::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_70c2b::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_571de(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<i16> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<i16>::base_dtor_35d75,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<i16>::base_dtor_35d75(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<i16>::base_TestBody_f29df,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_f796b(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_f29df(this: *mut Self) {
        rt::local!(values, [i16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        let expected = hash_range_i16_ptr(values as *mut i16, (values as *mut i16).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<i16>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<i16, *const i16>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<i16>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_i16_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<i16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i16_ref(dynamic_span),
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
                &hash_span_const_i16 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i16_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<i16>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_19fd5(static_span),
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
                &hash::<span_const_i16_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i16_128_ref(const_static_span),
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
                &base_hash_value_T_270_08bc5::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_fe499::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<i16>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<i16, *const i16>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<i16, 0>>::new_usize(values as *mut i16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<i16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i16_ref(empty_dynamic_span),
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
                &hash_span_const_i16 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i16_ref(empty_const_dynamic_span),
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
                &hash_span_i16_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_19fd5(empty_static_span),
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
                &base_hash_value_T_270_08bc5::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_fe499::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_35d75(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<i8> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<i8>::base_dtor_5d817,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<i8>::base_dtor_5d817(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<i8>::base_TestBody_76240,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_0da25(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_76240(this: *mut Self) {
        rt::local!(values, [i8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        let expected = hash_range_i8_ptr(values as *mut i8, (values as *mut i8).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<i8>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<i8, *const i8>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<i8>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_i8_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<i8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i8_ref(dynamic_span),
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
                &hash_span_const_i8 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i8_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<i8>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_af099(static_span),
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
                &hash::<span_const_i8_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i8_128_ref(const_static_span),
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
                &base_hash_value_T_270_79f5f::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_e8ec5::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<i8>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<i8, *const i8>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<i8, 0>>::new_usize(values as *mut i8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<i8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_i8_ref(empty_dynamic_span),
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
                &hash_span_const_i8 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_i8_ref(empty_const_dynamic_span),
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
                &hash_span_i8_0 { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_af099(empty_static_span),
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
                &base_hash_value_T_270_79f5f::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_e8ec5::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_5d817(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_HashSpanUsesHashRange_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<u8> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<u8>::base_dtor_644a9,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<u8>::base_dtor_644a9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<u8>::base_TestBody_2ff67,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_14557(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_2ff67(this: *mut Self) {
        rt::local!(values, [u8; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        let expected = hash_range_u8_ptr(values as *mut u8, (values as *mut u8).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<u8>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<u8>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_u8_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<u8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u8_ref(dynamic_span),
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
                &hash_span_const_u8 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u8_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<u8>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_1a17f(static_span),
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
                &hash::<span_const_u8_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u8_128_ref(const_static_span),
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
                &base_hash_value_T_270_3352d::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_3bc9b::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<u8>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<u8, 0>>::new_usize(values as *mut u8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<u8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u8_ref(empty_dynamic_span),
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
                &hash_span_const_u8 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u8_ref(empty_const_dynamic_span),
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
                &hash_span_u8_0 { _empty: 0, _of: std::marker::PhantomData }.base_call_T_const_1a17f(empty_static_span),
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
                &base_hash_value_T_270_3352d::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_3bc9b::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_644a9(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_HashSpanUsesHashRange_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<u32> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<u32>::base_dtor_57b97,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<u32>::base_dtor_57b97(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<u32>::base_TestBody_cca3b,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_a6d05(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_cca3b(this: *mut Self) {
        rt::local!(values, [u32; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        let expected = hash_range_u32_ptr(values as *mut u32, (values as *mut u32).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<u32>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<u32, *const u32>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<u32>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_u32_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<u32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u32_ref(dynamic_span),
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
                &hash_span_const_u32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u32_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<u32>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_a46b3(static_span),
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
                &hash::<span_const_u32_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u32_128_ref(const_static_span),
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
                &base_hash_value_T_270_96855::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_7b06d::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<u32>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<u32, *const u32>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<u32, 0>>::new_usize(values as *mut u32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<u32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u32_ref(empty_dynamic_span),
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
                &hash_span_const_u32 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u32_ref(empty_const_dynamic_span),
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
                &hash_span_u32_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_a46b3(empty_static_span),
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
                &base_hash_value_T_270_96855::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_7b06d::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_57b97(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<u64> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<u64>::base_dtor_45eb4,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<u64>::base_dtor_45eb4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<u64>::base_TestBody_5bbac,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_51304(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_5bbac(this: *mut Self) {
        rt::local!(values, [u64; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        let expected = hash_range_u64_ptr(values as *mut u64, (values as *mut u64).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<u64>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<u64, *const u64>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<u64>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_u64_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<u64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u64_ref(dynamic_span),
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
                &hash_span_const_u64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u64_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<u64>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_1a025(static_span),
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
                &hash::<span_const_u64_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u64_128_ref(const_static_span),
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
                &base_hash_value_T_270_1ff5b::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_88183::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<u64>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<u64, *const u64>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<u64, 0>>::new_usize(values as *mut u64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<u64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u64_ref(empty_dynamic_span),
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
                &hash_span_const_u64 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u64_ref(empty_const_dynamic_span),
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
                &hash_span_u64_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_1a025(empty_static_span),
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
                &base_hash_value_T_270_1ff5b::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_88183::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_45eb4(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<usize> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<usize>::base_dtor_57267,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<usize>::base_dtor_57267(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<usize>::base_TestBody_0b63a,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_ffc6e(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_0b63a(this: *mut Self) {
        rt::local!(values, [usize; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        let expected = hash_range_usize_ptr(values as *mut usize, (values as *mut usize).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<usize>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<usize, *const usize>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<usize>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_usize_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<usize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_usize_ref(dynamic_span),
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
                &hash_span_const_usize { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_usize_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<usize>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_1dcc7(static_span),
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
                &hash::<span_const_usize_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_usize_128_ref(const_static_span),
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
                &base_hash_value_T_270_7d3e5::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_0eda1::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<usize>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<usize, *const usize>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<usize, 0>>::new_usize(values as *mut usize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<usize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_usize_ref(empty_dynamic_span),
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
                &hash_span_const_usize { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_usize_ref(empty_const_dynamic_span),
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
                &hash_span_usize_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_1dcc7(empty_static_span),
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
                &base_hash_value_T_270_7d3e5::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_0eda1::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_57267(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_HashSpanUsesHashRange_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_HashSpanUsesHashRange_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_HashSpanUsesHashRange_Test_vtable::<u16> {
        destroy: HashingTest_HashSpanUsesHashRange_Test::<u16>::base_dtor_c5fec,
        delete: |p0| unsafe {
            HashingTest_HashSpanUsesHashRange_Test::<u16>::base_dtor_c5fec(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_HashSpanUsesHashRange_Test::<u16>::base_TestBody_ac9b7,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_HashSpanUsesHashRange_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_2f1a1(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HashingTest_HashSpanUsesHashRange_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_ac9b7(this: *mut Self) {
        rt::local!(values, [u16; 128]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        let expected = hash_range_u16_ptr(values as *mut u16, (values as *mut u16).add(rt::len(values)));
        let dynamic_span = <__Cr_span_af3c9<u16>>::__Cr_new_T_452_e3f5f::<128>(values);
        let const_dynamic_span = __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_452_73aef::<128>(values);
        let static_span = <__Cr_span_a3ba1<u16>>::__Cr_new_T_dfc59(values);
        let const_static_span = span_const_u16_128::__Cr_new_T_240b5(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<__Cr_span_af3c9<u16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u16_ref(dynamic_span),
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
                &hash_span_const_u16 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u16_ref(const_dynamic_span),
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
                &hash::<__Cr_span_a3ba1<u16>> { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_15b83(static_span),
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
                &hash::<span_const_u16_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u16_128_ref(const_static_span),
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
                &base_hash_value_T_270_98b81::<128>(static_span),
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
        let expected_combined = (*Hasher::AddHash(&mut Hasher::new(), expected)).hash();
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
                &Hasher::base_Combine_T_151_9a88f::<128>(static_span),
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
        let empty_dynamic_span = <__Cr_span_af3c9<u16>>::__Cr_new_eeca1();
        let empty_const_dynamic_span = __Cr_span_af3c9::<u16, *const u16>::__Cr_new_3936d();
        let empty_static_span = <__Cr_span_a3ba1<u16, 0>>::new_usize(values as *mut u16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<__Cr_span_af3c9<u16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_u16_ref(empty_dynamic_span),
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
                &hash_span_const_u16 { _empty: 0, _of: std::marker::PhantomData }
                    .call_span_const_u16_ref(empty_const_dynamic_span),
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
                &hash_span_u16_0 { _empty: 0, _of: std::marker::PhantomData }
                    .base_call_T_const_15b83(empty_static_span),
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
                &base_hash_value_T_270_98b81::<0>(empty_static_span),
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
        let expected_empty_combined = (*Hasher::AddHash(&mut Hasher::new(), expected_empty)).hash();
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
                &Hasher::base_Combine_T_151_9a88f::<0>(empty_static_span),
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
    pub unsafe fn base_dtor_c5fec(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_HashSpanUsesHashRange_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_HashSpanUsesHashRange_registered_() {
    *gtest_HashingTest_HashSpanUsesHashRange_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_16915(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 122);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"HashSpanUsesHashRange".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualTo_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut HashingTest_BitEqualTo_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_BitEqualTo_Test_f64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<f64> {
            destroy: HashingTest_BitEqualTo_Test::<f64>::base_dtor_f9a1e,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<f64>::base_dtor_f9a1e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<f64>::base_TestBody_e0b52,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_af3e3(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_e0b52(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f64);
        for _ in 0..128usize {
            let mut v1 = 0.0f64;
            let mut v2 = 0.0f64;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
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
    pub unsafe fn base_dtor_f9a1e(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_BitEqualTo_Test_f32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<f32> {
            destroy: HashingTest_BitEqualTo_Test::<f32>::base_dtor_337ce,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<f32>::base_dtor_337ce(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<f32>::base_TestBody_0ee3d,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_55b67(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_0ee3d(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_f32);
        for _ in 0..128usize {
            let mut v1 = 0.0f32;
            let mut v2 = 0.0f32;
            RandomNumberGenerator::NextBytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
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
    pub unsafe fn base_dtor_337ce(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_BitEqualTo_Test_i32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<i32> {
            destroy: HashingTest_BitEqualTo_Test::<i32>::base_dtor_133cd,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<i32>::base_dtor_133cd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<i32>::base_TestBody_96c83,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_d4876(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_96c83(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_i32);
        for _ in 0..128usize {
            let mut v1: i32 = 0;
            let mut v2: i32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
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
                    &__Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData }
                        .__Cr_call_T_T_const_d51b9(v1, v2),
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
    pub unsafe fn base_dtor_133cd(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_BitEqualTo_Test_i64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<i64> {
            destroy: HashingTest_BitEqualTo_Test::<i64>::base_dtor_2f16c,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<i64>::base_dtor_2f16c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<i64>::base_TestBody_c3ccd,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_59be9(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c3ccd(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_i64);
        for _ in 0..128usize {
            let mut v1: i64 = 0;
            let mut v2: i64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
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
                    &__Cr_equal_to_7c429::<i64> { _empty: 0, _of: std::marker::PhantomData }.call_i64_ref(v1, v2),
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
    pub unsafe fn base_dtor_2f16c(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_BitEqualTo_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualTo_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualTo_Test_vtable::<isize> {
        destroy: HashingTest_BitEqualTo_Test::<isize>::base_dtor_f8102,
        delete: |p0| unsafe {
            HashingTest_BitEqualTo_Test::<isize>::base_dtor_f8102(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualTo_Test::<isize>::base_TestBody_7c906,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualTo_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_3236e(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_7c906(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_isize);
        for _ in 0..128usize {
            let mut v1: isize = 0;
            let mut v2: isize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<isize>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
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
                    &__Cr_equal_to_7c429::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize_ref(v1, v2),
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
    pub unsafe fn base_dtor_f8102(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_BitEqualTo_Test_i16_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<i16> {
            destroy: HashingTest_BitEqualTo_Test::<i16>::base_dtor_1b397,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<i16>::base_dtor_1b397(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<i16>::base_TestBody_08add,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_9478b(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_08add(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_i16);
        for _ in 0..128usize {
            let mut v1: i16 = 0;
            let mut v2: i16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i16>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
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
                    &__Cr_equal_to_7c429::<i16> { _empty: 0, _of: std::marker::PhantomData }.call_i16_ref(v1, v2),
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
    pub unsafe fn base_dtor_1b397(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_BitEqualTo_Test_i8_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<i8> {
            destroy: HashingTest_BitEqualTo_Test::<i8>::base_dtor_00db2,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<i8>::base_dtor_00db2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<i8>::base_TestBody_827de,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_d5bdf(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_827de(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_i8);
        for _ in 0..128usize {
            let mut v1: i8 = 0;
            let mut v2: i8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i8>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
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
                    &__Cr_equal_to_7c429::<i8> { _empty: 0, _of: std::marker::PhantomData }.call_i8_ref(v1, v2),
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
    pub unsafe fn base_dtor_00db2(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_BitEqualTo_Test_u8_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<u8> {
            destroy: HashingTest_BitEqualTo_Test::<u8>::base_dtor_22932,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<u8>::base_dtor_22932(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<u8>::base_TestBody_d0e30,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_56018(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_d0e30(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_u8);
        for _ in 0..128usize {
            let mut v1: u8 = 0;
            let mut v2: u8 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u8>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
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
                    &__Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData }
                        .__Cr_call_T_T_const_d76db(v1, v2),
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
    pub unsafe fn base_dtor_22932(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_BitEqualTo_Test_u32_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<u32> {
            destroy: HashingTest_BitEqualTo_Test::<u32>::base_dtor_c3e81,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<u32>::base_dtor_c3e81(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<u32>::base_TestBody_86676,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_273b2(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_86676(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_u32);
        for _ in 0..128usize {
            let mut v1: u32 = 0;
            let mut v2: u32 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u32>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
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
                    &__Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData }
                        .__Cr_call_T_T_const_93df7(v1, v2),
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
    pub unsafe fn base_dtor_c3e81(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_BitEqualTo_Test_u64_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<u64> {
            destroy: HashingTest_BitEqualTo_Test::<u64>::base_dtor_53ce1,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<u64>::base_dtor_53ce1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<u64>::base_TestBody_583ff,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_b3ad9(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_583ff(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_u64);
        for _ in 0..128usize {
            let mut v1: u64 = 0;
            let mut v2: u64 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u64>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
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
                    &__Cr_equal_to_7c429::<u64> { _empty: 0, _of: std::marker::PhantomData }.call_u64_ref(v1, v2),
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
    pub unsafe fn base_dtor_53ce1(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_BitEqualTo_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualTo_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualTo_Test_vtable::<usize> {
        destroy: HashingTest_BitEqualTo_Test::<usize>::base_dtor_a09f6,
        delete: |p0| unsafe {
            HashingTest_BitEqualTo_Test::<usize>::base_dtor_a09f6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualTo_Test::<usize>::base_TestBody_e177c,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualTo_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_82a66(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_e177c(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_usize);
        for _ in 0..128usize {
            let mut v1: usize = 0;
            let mut v2: usize = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<usize>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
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
                    &__Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(v1, v2),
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
    pub unsafe fn base_dtor_a09f6(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_BitEqualTo_Test_u16_VTABLE: rt::Const<(rt::VTable<HashingTest_BitEqualTo_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTest_BitEqualTo_Test_vtable::<u16> {
            destroy: HashingTest_BitEqualTo_Test::<u16>::base_dtor_2e72f,
            delete: |p0| unsafe {
                HashingTest_BitEqualTo_Test::<u16>::base_dtor_2e72f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HashingTest_BitEqualTo_Test::<u16>::base_TestBody_b203d,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl HashingTest_BitEqualTo_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_ae883(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = &raw const HashingTest_BitEqualTo_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_b203d(this: *mut Self) {
        let pred = rt::room!(bit_equal_to_u16);
        for _ in 0..128usize {
            let mut v1: u16 = 0;
            let mut v2: u16 = 0;
            RandomNumberGenerator::NextBytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u16>(),
            );
            RandomNumberGenerator::NextBytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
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
                    &__Cr_equal_to_7c429::<u16> { _empty: 0, _of: std::marker::PhantomData }
                        .__Cr_call_T_T_const_638f9(v1, v2),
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
    pub unsafe fn base_dtor_2e72f(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_BitEqualTo_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_BitEqualTo_registered_() {
    *gtest_HashingTest_BitEqualTo_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_81e9c(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 171);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"BitEqualTo".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(
        *mut HashingTest_BitEqualToImpliesSameBitHash_Test<gtest_TypeParam_>,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_f64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<f64> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<f64>::base_dtor_b6ce8,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<f64>::base_dtor_b6ce8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<f64>::base_TestBody_c4d6f,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<f64> {
    #[inline]
    pub unsafe fn base_ctor_6e2f0(this: *mut Self) {
        HashingTest::<f64>::base_ctor_32d0d(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c4d6f(this: *mut Self) {
        let h = rt::room!(bit_hash_f64);
        let e = rt::room!(bit_equal_to_f64);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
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
    pub unsafe fn base_dtor_b6ce8(this: *mut Self) {
        HashingTest::<f64>::base_dtor_82a2f(this as *mut HashingTest<f64>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_f32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<f32> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<f32>::base_dtor_163c3,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<f32>::base_dtor_163c3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<f32>::base_TestBody_015e9,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<f32> {
    #[inline]
    pub unsafe fn base_ctor_c906b(this: *mut Self) {
        HashingTest::<f32>::base_ctor_d4f2f(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_015e9(this: *mut Self) {
        let h = rt::room!(bit_hash_f32);
        let e = rt::room!(bit_equal_to_f32);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_f32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_f32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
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
    pub unsafe fn base_dtor_163c3(this: *mut Self) {
        HashingTest::<f32>::base_dtor_da4b3(this as *mut HashingTest<f32>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<i32> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<i32>::base_dtor_30fbf,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<i32>::base_dtor_30fbf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<i32>::base_TestBody_5a896,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<i32> {
    #[inline]
    pub unsafe fn base_ctor_0b83b(this: *mut Self) {
        HashingTest::<i32>::base_ctor_c4167(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_5a896(this: *mut Self) {
        let h = rt::room!(bit_hash_i32);
        let e = rt::room!(bit_equal_to_i32);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<i32> { _empty: 0, _of: std::marker::PhantomData })
                                            .__Cr_call_T_T_const_d51b9(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i32> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i32_ref(v1),
                                                    &hash::<i32> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i32_ref(v2),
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
    pub unsafe fn base_dtor_30fbf(this: *mut Self) {
        HashingTest::<i32>::base_dtor_dd4c3(this as *mut HashingTest<i32>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<i64> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<i64>::base_dtor_fd9d9,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<i64>::base_dtor_fd9d9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<i64>::base_TestBody_14dbc,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<i64> {
    #[inline]
    pub unsafe fn base_ctor_fda71(this: *mut Self) {
        HashingTest::<i64>::base_ctor_fda0d(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_14dbc(this: *mut Self) {
        let h = rt::room!(bit_hash_i64);
        let e = rt::room!(bit_equal_to_i64);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<i64> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_i64_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i64> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i64_ref(v1),
                                                    &hash::<i64> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i64_ref(v2),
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
    pub unsafe fn base_dtor_fd9d9(this: *mut Self) {
        HashingTest::<i64>::base_dtor_f5cd4(this as *mut HashingTest<i64>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_isize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<isize> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<isize>::base_dtor_74b04,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<isize>::base_dtor_74b04(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<isize>::base_TestBody_00e44,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<isize> {
    #[inline]
    pub unsafe fn base_ctor_260e0(this: *mut Self) {
        HashingTest::<isize>::base_ctor_e4aff(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_00e44(this: *mut Self) {
        let h = rt::room!(bit_hash_isize);
        let e = rt::room!(bit_equal_to_isize);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_isize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_isize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<isize> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_isize_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<isize> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_isize_ref(v1),
                                                    &hash::<isize> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_isize_ref(v2),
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
    pub unsafe fn base_dtor_74b04(this: *mut Self) {
        HashingTest::<isize>::base_dtor_29668(this as *mut HashingTest<isize>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<i16> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<i16>::base_dtor_17fa6,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<i16>::base_dtor_17fa6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<i16>::base_TestBody_62c49,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<i16> {
    #[inline]
    pub unsafe fn base_ctor_a1ad4(this: *mut Self) {
        HashingTest::<i16>::base_ctor_89478(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_62c49(this: *mut Self) {
        let h = rt::room!(bit_hash_i16);
        let e = rt::room!(bit_equal_to_i16);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_i16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_i16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<i16> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_i16_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i16> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i16_ref(v1),
                                                    &hash::<i16> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_i16_ref(v2),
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
    pub unsafe fn base_dtor_17fa6(this: *mut Self) {
        HashingTest::<i16>::base_dtor_5abfe(this as *mut HashingTest<i16>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_i8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<i8> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<i8>::base_dtor_01b62,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<i8>::base_dtor_01b62(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<i8>::base_TestBody_c3b1e,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<i8> {
    #[inline]
    pub unsafe fn base_ctor_e2bd7(this: *mut Self) {
        HashingTest::<i8>::base_ctor_11ed4(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_c3b1e(this: *mut Self) {
        let h = rt::room!(bit_hash_i8);
        let e = rt::room!(bit_equal_to_i8);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<i8> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_i8_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i8> { _empty: 0, _of: std::marker::PhantomData }
                                                        .base_call_i8_ref_const_8d0f3(v1),
                                                    &hash::<i8> { _empty: 0, _of: std::marker::PhantomData }
                                                        .base_call_i8_ref_const_8d0f3(v2),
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
    pub unsafe fn base_dtor_01b62(this: *mut Self) { HashingTest::<i8>::base_dtor_4da6d(this as *mut HashingTest<i8>); }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u8_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<u8> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<u8>::base_dtor_716f5,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<u8>::base_dtor_716f5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<u8>::base_TestBody_16e44,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<u8> {
    #[inline]
    pub unsafe fn base_ctor_f097c(this: *mut Self) {
        HashingTest::<u8>::base_ctor_63847(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_16e44(this: *mut Self) {
        let h = rt::room!(bit_hash_u8);
        let e = rt::room!(bit_equal_to_u8);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u8(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<u8> { _empty: 0, _of: std::marker::PhantomData })
                                            .__Cr_call_T_T_const_d76db(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u8_ref(v1),
                                                    &hash::<u8> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u8_ref(v2),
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
    pub unsafe fn base_dtor_716f5(this: *mut Self) { HashingTest::<u8>::base_dtor_a0572(this as *mut HashingTest<u8>); }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u32_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<u32> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<u32>::base_dtor_a78da,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<u32>::base_dtor_a78da(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<u32>::base_TestBody_91bb1,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<u32> {
    #[inline]
    pub unsafe fn base_ctor_5457e(this: *mut Self) {
        HashingTest::<u32>::base_ctor_b9960(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_91bb1(this: *mut Self) {
        let h = rt::room!(bit_hash_u32);
        let e = rt::room!(bit_equal_to_u32);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<u32> { _empty: 0, _of: std::marker::PhantomData })
                                            .__Cr_call_T_T_const_93df7(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<u32> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u32_ref(v1),
                                                    &hash::<u32> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u32_ref(v2),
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
    pub unsafe fn base_dtor_a78da(this: *mut Self) {
        HashingTest::<u32>::base_dtor_77234(this as *mut HashingTest<u32>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u64_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<u64> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<u64>::base_dtor_e5025,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<u64>::base_dtor_e5025(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<u64>::base_TestBody_06d23,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<u64> {
    #[inline]
    pub unsafe fn base_ctor_4e901(this: *mut Self) {
        HashingTest::<u64>::base_ctor_eeec7(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_06d23(this: *mut Self) {
        let h = rt::room!(bit_hash_u64);
        let e = rt::room!(bit_equal_to_u64);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<u64> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_u64_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<u64> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u64_ref(v1),
                                                    &hash::<u64> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u64_ref(v2),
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
    pub unsafe fn base_dtor_e5025(this: *mut Self) {
        HashingTest::<u64>::base_dtor_3cb13(this as *mut HashingTest<u64>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_usize_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<usize> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<usize>::base_dtor_58297,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<usize>::base_dtor_58297(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<usize>::base_TestBody_30054,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<usize> {
    #[inline]
    pub unsafe fn base_ctor_a1433(this: *mut Self) {
        HashingTest::<usize>::base_ctor_7c7ab(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_30054(this: *mut Self) {
        let h = rt::room!(bit_hash_usize);
        let e = rt::room!(bit_equal_to_usize);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_usize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<usize> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_usize_ref(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<usize> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_usize_ref(v1),
                                                    &hash::<usize> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_usize_ref(v2),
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
    pub unsafe fn base_dtor_58297(this: *mut Self) {
        HashingTest::<usize>::base_dtor_7f2a9(this as *mut HashingTest<usize>);
    }
}

pub static HashingTest_BitEqualToImpliesSameBitHash_Test_u16_VTABLE: rt::Const<(
    rt::VTable<HashingTest_BitEqualToImpliesSameBitHash_Test_vtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_BitEqualToImpliesSameBitHash_Test_vtable::<u16> {
        destroy: HashingTest_BitEqualToImpliesSameBitHash_Test::<u16>::base_dtor_4f754,
        delete: |p0| unsafe {
            HashingTest_BitEqualToImpliesSameBitHash_Test::<u16>::base_dtor_4f754(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HashingTest_BitEqualToImpliesSameBitHash_Test::<u16>::base_TestBody_45343,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl HashingTest_BitEqualToImpliesSameBitHash_Test<u16> {
    #[inline]
    pub unsafe fn base_ctor_b843a(this: *mut Self) {
        HashingTest::<u16>::base_ctor_25591(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HashingTest_BitEqualToImpliesSameBitHash_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn base_TestBody_45343(this: *mut Self) {
        let h = rt::room!(bit_hash_u16);
        let e = rt::room!(bit_equal_to_u16);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::NextBytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace_188, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_188,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::op_shl_u16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<3>(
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
                    let _gtest_trace_188 = rt::guard(gtest_trace_188);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_189, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_189,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::op_shl_u16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<3>(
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
                                    let _gtest_trace_189 = rt::guard(gtest_trace_189);
                                    while !v2_done {
                                        if (__Cr_equal_to_7c429::<u16> { _empty: 0, _of: std::marker::PhantomData })
                                            .__Cr_call_T_T_const_638f9(v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<u16> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u16_ref(v1),
                                                    &hash::<u16> { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_u16_ref(v2),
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
    pub unsafe fn base_dtor_4f754(this: *mut Self) {
        HashingTest::<u16>::base_dtor_a7c29(this as *mut HashingTest<u16>);
    }
}

pub static gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_() {
    *gtest_HashingTest_BitEqualToImpliesSameBitHash_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_425d>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_9d05d(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 183);
            t_1.live()
        }, c"HashingTest".as_ptr(), c"BitEqualToImpliesSameBitHash".as_ptr(), 0, {
            GenerateNames_65fa(t_3.p());
            t_3.live()
        })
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
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_214, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_214,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            214,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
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
                    let _gtest_trace_214 = rt::guard(gtest_trace_214);
                    while !x_done {
                        for y in
                            rt::values_in(HashingTest_HashUsesArgumentDependentLookup_Test_TestBody_kDoubleValues.p())
                        {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_215, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_215,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            215,
                                            Message::op_shl_f64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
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
                                    let _gtest_trace_215 = rt::guard(gtest_trace_215);
                                    while !y_done {
                                        {
                                            let h = rt::room!(hash<Foo>);
                                            let mut foo = Foo { x, y };
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"hash_combine(x, y)".as_ptr(),
                                                    c"h(foo)".as_ptr(),
                                                    &hash_combine_i32_f64(x, &raw const y),
                                                    &h.call_Foo_ref(&raw const foo),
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
                                            let foo_span =
                                                __Cr_span_af3c9::<Foo, *const Foo>::__Cr_new_T_usize_439_87c3f(
                                                    &raw mut foo,
                                                    1,
                                                );
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::Compare_usize_usize(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash<std::span<const Foo>>{}(foo_span)".as_ptr(),
                                                    &hash_range_Foo_ptr(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash_span_const_Foo { _empty: 0, _of: std::marker::PhantomData }
                                                        .call_span_const_Foo_ref(foo_span),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5835_d5835);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashUsesArgumentDependentLookup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                208,
            ),
            __Cr_unique_ptr_5835_d5835::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_HashUsesArgumentDependentLookup_Test>>(
                    TestFactoryImpl::<HashingTest_HashUsesArgumentDependentLookup_Test>::internal_new_250a7(),
                );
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a4e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitEqualToFloat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_3a4e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_BitEqualToFloat_Test>>(TestFactoryImpl::<
                    HashingTest_BitEqualToFloat_Test,
                >::internal_new_60bf9(
                ));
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitHashFloatDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_21b2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test>,
                >(TestFactoryImpl::<
                    HashingTest_BitHashFloatDifferentForZeroAndMinusZero_Test,
                >::internal_new_54bb1());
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size_: 45,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9988);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitEqualToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_9988::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HashingTest_BitEqualToDouble_Test>>(TestFactoryImpl::<
                    HashingTest_BitEqualToDouble_Test,
                >::internal_new_cf4c4(
                ));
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6f8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitHashDoubleDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_b6f8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test>,
                >(TestFactoryImpl::<
                    HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test,
                >::internal_new_4846c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTest_BitHashDoubleDifferentForZeroAndMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
