// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vlq-unittest.cc

use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_8bc4, unique_ptr_9451, unique_ptr_97e7, unique_ptr_TestFactoryImpl_VLQ_Random_Test,
    unique_ptr_c7e7, unique_ptr_c8fc,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vlq::{VLQDecode, VLQDecodeUnsigned_u8_ptr, VLQEncodeUnsigned_allocator_u8};
use crate::test_::unittests::copies::src::base::vlq::VLQEncode_allocator_u8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_gtest_random_seed, GetTestTypeId, MakeAndRegisterTestInfo,
};

pub unsafe fn ExpectedBytesUsed(value: isize, is_signed: bool) -> i32 {
    let mut bits = value as usize;
    if is_signed {
        bits = (if value < 0 { value.wrapping_neg() } else { value } << 1) as usize;
    }
    let mut num_bits: i32 = 0;
    while bits != 0 {
        num_bits = num_bits.wrapping_add(1);
        bits >>= 1;
    }
    rt::f32_to_i32(__math_ceil_f32_c1fa4(num_bits as f32 / 7.0)).max(1)
}

pub unsafe fn TestVLQUnsignedEquals(value: u32) {
    let mut buffer = vector_JsType::new();
    let _buffer = rt::guard(&raw mut buffer);
    VLQEncodeUnsigned_allocator_u8(&raw mut buffer, value);
    let data_start = vector_JsType::data(&raw mut buffer);
    let mut index: i32 = 0;
    let expected_bytes_used = ExpectedBytesUsed(value as isize, false);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"buffer.size()".as_ptr(),
            c"static_cast<size_t>(expected_bytes_used)".as_ptr(),
            &vector_JsType::size(&raw const buffer),
            &(expected_bytes_used as usize),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    36,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_u32(
            &raw mut gtest_ar,
            c"value".as_ptr(),
            c"VLQDecodeUnsigned(data_start, &index)".as_ptr(),
            &raw const value,
            &VLQDecodeUnsigned_u8_ptr(data_start, &raw mut index),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    37,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"index".as_ptr(),
            c"expected_bytes_used".as_ptr(),
            &raw const index,
            &raw const expected_bytes_used,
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    38,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn TestVLQEquals(value: i32) {
    let mut buffer = vector_JsType::new();
    let _buffer = rt::guard(&raw mut buffer);
    VLQEncode_allocator_u8(&raw mut buffer, value);
    let data_start = vector_JsType::data(&raw mut buffer);
    let mut index: i32 = 0;
    let expected_bytes_used = ExpectedBytesUsed(value as isize, true);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"buffer.size()".as_ptr(),
            c"static_cast<size_t>(expected_bytes_used)".as_ptr(),
            &vector_JsType::size(&raw const buffer),
            &(expected_bytes_used as usize),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    47,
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
            c"value".as_ptr(),
            c"VLQDecode(data_start, &index)".as_ptr(),
            &raw const value,
            &VLQDecode(data_start, &raw mut index),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    48,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"index".as_ptr(),
            c"expected_bytes_used".as_ptr(),
            &raw const index,
            &raw const expected_bytes_used,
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    49,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Unsigned_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Unsigned_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_Unsigned_Test),
    pub delete: unsafe fn(*mut VLQ_Unsigned_Test),
    pub SetUp: unsafe fn(*mut VLQ_Unsigned_Test),
    pub TearDown: unsafe fn(*mut VLQ_Unsigned_Test),
    pub TestBody: unsafe fn(*mut VLQ_Unsigned_Test),
    pub Setup: unsafe fn(*mut VLQ_Unsigned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_Unsigned_Test_VTABLE: rt::Const<(rt::VTable<VLQ_Unsigned_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQ_Unsigned_Test_vtable {
            destroy: VLQ_Unsigned_Test::dtor,
            delete: |p0| unsafe {
                VLQ_Unsigned_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQ_Unsigned_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQ_Unsigned_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQUnsignedEquals(0);
        TestVLQUnsignedEquals(1);
        TestVLQUnsignedEquals(63);
        TestVLQUnsignedEquals(64);
        TestVLQUnsignedEquals(127);
        TestVLQUnsignedEquals(255);
        TestVLQUnsignedEquals(256);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_Unsigned_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_Unsigned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_Unsigned_Test_test_info_() {
    *VLQ_Unsigned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unsigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                52,
            ),
            unique_ptr_97e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_Unsigned_Test>>(
                    TestFactoryImpl::<VLQ_Unsigned_Test>::internal_new_0d88a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_Unsigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Positive_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Positive_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_Positive_Test),
    pub delete: unsafe fn(*mut VLQ_Positive_Test),
    pub SetUp: unsafe fn(*mut VLQ_Positive_Test),
    pub TearDown: unsafe fn(*mut VLQ_Positive_Test),
    pub TestBody: unsafe fn(*mut VLQ_Positive_Test),
    pub Setup: unsafe fn(*mut VLQ_Positive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_Positive_Test_VTABLE: rt::Const<(rt::VTable<VLQ_Positive_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQ_Positive_Test_vtable {
            destroy: VLQ_Positive_Test::dtor,
            delete: |p0| unsafe {
                VLQ_Positive_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQ_Positive_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQ_Positive_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQEquals(0);
        TestVLQEquals(1);
        TestVLQEquals(63);
        TestVLQEquals(64);
        TestVLQEquals(127);
        TestVLQEquals(255);
        TestVLQEquals(256);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_Positive_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_Positive_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_Positive_Test_test_info_() {
    *VLQ_Positive_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bc4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Positive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_8bc4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_Positive_Test>>(
                    TestFactoryImpl::<VLQ_Positive_Test>::internal_new_2b53f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_Positive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Negative_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Negative_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_Negative_Test),
    pub delete: unsafe fn(*mut VLQ_Negative_Test),
    pub SetUp: unsafe fn(*mut VLQ_Negative_Test),
    pub TearDown: unsafe fn(*mut VLQ_Negative_Test),
    pub TestBody: unsafe fn(*mut VLQ_Negative_Test),
    pub Setup: unsafe fn(*mut VLQ_Negative_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_Negative_Test_VTABLE: rt::Const<(rt::VTable<VLQ_Negative_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQ_Negative_Test_vtable {
            destroy: VLQ_Negative_Test::dtor,
            delete: |p0| unsafe {
                VLQ_Negative_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQ_Negative_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQ_Negative_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQEquals(-1);
        TestVLQEquals(-63);
        TestVLQEquals(-64);
        TestVLQEquals(-127);
        TestVLQEquals(-255);
        TestVLQEquals(-256);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_Negative_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_Negative_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_Negative_Test_test_info_() {
    *VLQ_Negative_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Negative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_c8fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_Negative_Test>>(
                    TestFactoryImpl::<VLQ_Negative_Test>::internal_new_ead8b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_Negative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_LimitsUnsigned_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_LimitsUnsigned_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_LimitsUnsigned_Test),
    pub delete: unsafe fn(*mut VLQ_LimitsUnsigned_Test),
    pub SetUp: unsafe fn(*mut VLQ_LimitsUnsigned_Test),
    pub TearDown: unsafe fn(*mut VLQ_LimitsUnsigned_Test),
    pub TestBody: unsafe fn(*mut VLQ_LimitsUnsigned_Test),
    pub Setup: unsafe fn(*mut VLQ_LimitsUnsigned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_LimitsUnsigned_Test_VTABLE: rt::Const<(rt::VTable<VLQ_LimitsUnsigned_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQ_LimitsUnsigned_Test_vtable {
            destroy: VLQ_LimitsUnsigned_Test::dtor,
            delete: |p0| unsafe {
                VLQ_LimitsUnsigned_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQ_LimitsUnsigned_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQ_LimitsUnsigned_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQEquals(u8::MAX as i32);
        TestVLQEquals(u8::MAX as i32 - 1);
        TestVLQEquals(u8::MAX as i32 + 1);
        TestVLQEquals(u16::MAX as i32);
        TestVLQEquals(u16::MAX as i32 - 1);
        TestVLQEquals(u16::MAX as i32 + 1);
        TestVLQEquals(u32::MAX as i32);
        TestVLQEquals((u32::MAX - 1) as i32);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_LimitsUnsigned_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_LimitsUnsigned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_LimitsUnsigned_Test_test_info_() {
    *VLQ_LimitsUnsigned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitsUnsigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_c7e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_LimitsUnsigned_Test>>(TestFactoryImpl::<
                    VLQ_LimitsUnsigned_Test,
                >::internal_new_096d1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_LimitsUnsigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_LimitsSigned_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_LimitsSigned_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_LimitsSigned_Test),
    pub delete: unsafe fn(*mut VLQ_LimitsSigned_Test),
    pub SetUp: unsafe fn(*mut VLQ_LimitsSigned_Test),
    pub TearDown: unsafe fn(*mut VLQ_LimitsSigned_Test),
    pub TestBody: unsafe fn(*mut VLQ_LimitsSigned_Test),
    pub Setup: unsafe fn(*mut VLQ_LimitsSigned_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_LimitsSigned_Test_VTABLE: rt::Const<(rt::VTable<VLQ_LimitsSigned_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQ_LimitsSigned_Test_vtable {
            destroy: VLQ_LimitsSigned_Test::dtor,
            delete: |p0| unsafe {
                VLQ_LimitsSigned_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: VLQ_LimitsSigned_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl VLQ_LimitsSigned_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        TestVLQEquals(i8::MAX as i32);
        TestVLQEquals(i8::MAX as i32 - 1);
        TestVLQEquals(i8::MAX as i32 + 1);
        TestVLQEquals(i16::MAX as i32);
        TestVLQEquals(i16::MAX as i32 - 1);
        TestVLQEquals(i16::MAX as i32 + 1);
        TestVLQEquals(i32::MAX);
        TestVLQEquals(i32::MAX - 1);
        TestVLQEquals(i8::MIN as i32);
        TestVLQEquals(i8::MIN as i32 - 1);
        TestVLQEquals(i8::MIN as i32 + 1);
        TestVLQEquals(i16::MIN as i32);
        TestVLQEquals(i16::MIN as i32 - 1);
        TestVLQEquals(i16::MIN as i32 + 1);
        // int32_t::min() is not supported.
        TestVLQEquals(i32::MIN + 1);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_LimitsSigned_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_LimitsSigned_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_LimitsSigned_Test_test_info_() {
    *VLQ_LimitsSigned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9451);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitsSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_9451::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_LimitsSigned_Test>>(TestFactoryImpl::<
                    VLQ_LimitsSigned_Test,
                >::internal_new_b23ef(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_LimitsSigned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Random_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQ_Random_Test_vtable {
    pub destroy: unsafe fn(*mut VLQ_Random_Test),
    pub delete: unsafe fn(*mut VLQ_Random_Test),
    pub SetUp: unsafe fn(*mut VLQ_Random_Test),
    pub TearDown: unsafe fn(*mut VLQ_Random_Test),
    pub TestBody: unsafe fn(*mut VLQ_Random_Test),
    pub Setup: unsafe fn(*mut VLQ_Random_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VLQ_Random_Test_VTABLE: rt::Const<(rt::VTable<VLQ_Random_Test_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VLQ_Random_Test_vtable {
        destroy: VLQ_Random_Test::dtor,
        delete: |p0| unsafe {
            VLQ_Random_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VLQ_Random_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VLQ_Random_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *FLAGS_gtest_random_seed.p() as isize);
        for _ in 0..VLQ_Random_Test_TestBody_RANDOM_RUNS {
            TestVLQUnsignedEquals(RandomNumberGenerator::NextInt_i32(rng, i32::MAX) as u32);
        }
        for _ in 0..VLQ_Random_Test_TestBody_RANDOM_RUNS {
            TestVLQEquals(RandomNumberGenerator::NextInt(rng));
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_Random_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VLQ_Random_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VLQ_Random_Test_test_info_() {
    *VLQ_Random_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_TestFactoryImpl_VLQ_Random_Test);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Random".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_TestFactoryImpl_VLQ_Random_Test::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VLQ_Random_Test>>(
                    TestFactoryImpl::<VLQ_Random_Test>::internal_new_ad44f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQ_Random_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const VLQ_Random_Test_TestBody_RANDOM_RUNS: i32 = 50;
