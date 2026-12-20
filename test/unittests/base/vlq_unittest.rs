// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vlq-unittest.cc

use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrVLQLimitsSignedTest, UniquePtrVLQLimitsUnsignedTest, UniquePtrVLQNegativeTest, UniquePtrVLQPositiveTest,
    UniquePtrVLQRandomTest, UniquePtrVLQUnsignedTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vlq::{vlq_decode, vlq_decode_unsigned_str, vlq_encode_unsigned_u8};
use crate::test_::unittests::copies::src::base::vlq::vlq_encode_u8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_test_type_id, make_and_register_test_info,
};

pub unsafe fn expected_bytes_used(value: isize, is_signed: bool) -> i32 {
    let mut bits = value as usize;
    if is_signed {
        bits = (if value < 0 { value.wrapping_neg() } else { value } << 1) as usize;
    }
    let mut num_bits: i32 = 0;
    while bits != 0 {
        num_bits = num_bits.wrapping_add(1);
        bits >>= 1;
    }
    rt::f32_to_i32(ceil_2(num_bits as f32 / 7.0)).max(1)
}

pub unsafe fn test_vlq_unsigned_equals(value: u32) {
    rt::scoped!(VectorWasmType, buffer = VectorWasmType::new());
    vlq_encode_unsigned_u8(&raw mut buffer, value);
    let data_start = VectorWasmType::data(&raw mut buffer);
    let mut index: i32 = 0;
    let expected_bytes_used = self::expected_bytes_used(value as isize, false);
    expect_eq_3!(
        &VectorWasmType::size(&raw const buffer),
        &(expected_bytes_used as usize),
        c"buffer.size()",
        c"static_cast<size_t>(expected_bytes_used)",
        c"../../test/unittests/base/vlq-unittest.cc"
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_u32(
            &raw mut gtest_ar,
            c"value".as_ptr(),
            c"VLQDecodeUnsigned(data_start, &index)".as_ptr(),
            &raw const value,
            &vlq_decode_unsigned_str(data_start, &raw mut index),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    37,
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
            c"index".as_ptr(),
            c"expected_bytes_used".as_ptr(),
            &raw const index,
            &raw const expected_bytes_used,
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    38,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_vlq_equals(value: i32) {
    rt::scoped!(VectorWasmType, buffer = VectorWasmType::new());
    vlq_encode_u8(&raw mut buffer, value);
    let data_start = VectorWasmType::data(&raw mut buffer);
    let mut index: i32 = 0;
    let expected_bytes_used = self::expected_bytes_used(value as isize, true);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"buffer.size()".as_ptr(),
            c"static_cast<size_t>(expected_bytes_used)".as_ptr(),
            &VectorWasmType::size(&raw const buffer),
            &(expected_bytes_used as usize),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    47,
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
            c"value".as_ptr(),
            c"VLQDecode(data_start, &index)".as_ptr(),
            &raw const value,
            &vlq_decode(data_start, &raw mut index),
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    48,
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
            c"index".as_ptr(),
            c"expected_bytes_used".as_ptr(),
            &raw const index,
            &raw const expected_bytes_used,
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
                    c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                    49,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQUnsignedTest {
    pub base: Test,
}

impl VLQUnsignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_unsigned_equals(0);
        test_vlq_unsigned_equals(1);
        test_vlq_unsigned_equals(63);
        test_vlq_unsigned_equals(64);
        test_vlq_unsigned_equals(127);
        test_vlq_unsigned_equals(255);
        test_vlq_unsigned_equals(256);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQUnsignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unsigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                52,
            ),
            UniquePtrVLQUnsignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQUnsignedTest>>(TestFactoryImplVtable::<
                    VLQUnsignedTest,
                >::new_vlq_unsigned_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQUnsignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_UNSIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQUnsignedTestVtable {
    pub destroy: unsafe fn(*mut VLQUnsignedTest),
    pub delete: unsafe fn(*mut VLQUnsignedTest),
    pub set_up: unsafe fn(*mut VLQUnsignedTest),
    pub tear_down: unsafe fn(*mut VLQUnsignedTest),
    pub test_body: unsafe fn(*mut VLQUnsignedTest),
    pub setup: unsafe fn(*mut VLQUnsignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_UNSIGNED_TEST_VTABLE: rt::Const<(rt::VTable<VLQUnsignedTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VLQUnsignedTestVtable {
        destroy: VLQUnsignedTest::destroy,
        delete: |p0| unsafe {
            VLQUnsignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VLQUnsignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQPositiveTest {
    pub base: Test,
}

impl VLQPositiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_equals(0);
        test_vlq_equals(1);
        test_vlq_equals(63);
        test_vlq_equals(64);
        test_vlq_equals(127);
        test_vlq_equals(255);
        test_vlq_equals(256);
    }
}

pub static VLQ_POSITIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlq_positive_test_test_info() {
    *VLQ_POSITIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQPositiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Positive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrVLQPositiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQPositiveTest>>(TestFactoryImplVtable::<
                    VLQPositiveTest,
                >::new_vlq_positive_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQPositiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_POSITIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQPositiveTestVtable {
    pub destroy: unsafe fn(*mut VLQPositiveTest),
    pub delete: unsafe fn(*mut VLQPositiveTest),
    pub set_up: unsafe fn(*mut VLQPositiveTest),
    pub tear_down: unsafe fn(*mut VLQPositiveTest),
    pub test_body: unsafe fn(*mut VLQPositiveTest),
    pub setup: unsafe fn(*mut VLQPositiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_POSITIVE_TEST_VTABLE: rt::Const<(rt::VTable<VLQPositiveTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VLQPositiveTestVtable {
        destroy: VLQPositiveTest::destroy,
        delete: |p0| unsafe {
            VLQPositiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VLQPositiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQNegativeTest {
    pub base: Test,
}

impl VLQNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_equals(-1);
        test_vlq_equals(-63);
        test_vlq_equals(-64);
        test_vlq_equals(-127);
        test_vlq_equals(-255);
        test_vlq_equals(-256);
    }
}

pub static VLQ_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlq_negative_test_test_info() {
    *VLQ_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Negative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrVLQNegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQNegativeTest>>(TestFactoryImplVtable::<
                    VLQNegativeTest,
                >::new_vlq_negative_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_NEGATIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQNegativeTestVtable {
    pub destroy: unsafe fn(*mut VLQNegativeTest),
    pub delete: unsafe fn(*mut VLQNegativeTest),
    pub set_up: unsafe fn(*mut VLQNegativeTest),
    pub tear_down: unsafe fn(*mut VLQNegativeTest),
    pub test_body: unsafe fn(*mut VLQNegativeTest),
    pub setup: unsafe fn(*mut VLQNegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_NEGATIVE_TEST_VTABLE: rt::Const<(rt::VTable<VLQNegativeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VLQNegativeTestVtable {
        destroy: VLQNegativeTest::destroy,
        delete: |p0| unsafe {
            VLQNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VLQNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsUnsignedTest {
    pub base: Test,
}

impl VLQLimitsUnsignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_equals(u8::MAX as i32);
        test_vlq_equals(u8::MAX as i32 - 1);
        test_vlq_equals(u8::MAX as i32 + 1);
        test_vlq_equals(u16::MAX as i32);
        test_vlq_equals(u16::MAX as i32 - 1);
        test_vlq_equals(u16::MAX as i32 + 1);
        test_vlq_equals(u32::MAX as i32);
        test_vlq_equals((u32::MAX - 1) as i32);
    }
}

pub static VLQ_LIMITS_UNSIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlq_limits_unsigned_test_test_info() {
    *VLQ_LIMITS_UNSIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQLimitsUnsignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LimitsUnsigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrVLQLimitsUnsignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQLimitsUnsignedTest>>(TestFactoryImplVtable::<
                    VLQLimitsUnsignedTest,
                >::new_vlq_limits_unsigned_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQLimitsUnsignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_LIMITS_UNSIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsUnsignedTestVtable {
    pub destroy: unsafe fn(*mut VLQLimitsUnsignedTest),
    pub delete: unsafe fn(*mut VLQLimitsUnsignedTest),
    pub set_up: unsafe fn(*mut VLQLimitsUnsignedTest),
    pub tear_down: unsafe fn(*mut VLQLimitsUnsignedTest),
    pub test_body: unsafe fn(*mut VLQLimitsUnsignedTest),
    pub setup: unsafe fn(*mut VLQLimitsUnsignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_LIMITS_UNSIGNED_TEST_VTABLE: rt::Const<(rt::VTable<VLQLimitsUnsignedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQLimitsUnsignedTestVtable {
            destroy: VLQLimitsUnsignedTest::destroy,
            delete: |p0| unsafe {
                VLQLimitsUnsignedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQLimitsUnsignedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsSignedTest {
    pub base: Test,
}

impl VLQLimitsSignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_vlq_equals(i8::MAX as i32);
        test_vlq_equals(i8::MAX as i32 - 1);
        test_vlq_equals(i8::MAX as i32 + 1);
        test_vlq_equals(i16::MAX as i32);
        test_vlq_equals(i16::MAX as i32 - 1);
        test_vlq_equals(i16::MAX as i32 + 1);
        test_vlq_equals(i32::MAX);
        test_vlq_equals(i32::MAX - 1);
        test_vlq_equals(i8::MIN as i32);
        test_vlq_equals(i8::MIN as i32 - 1);
        test_vlq_equals(i8::MIN as i32 + 1);
        test_vlq_equals(i16::MIN as i32);
        test_vlq_equals(i16::MIN as i32 - 1);
        test_vlq_equals(i16::MIN as i32 + 1);
        // int32_t::min() is not supported.
        test_vlq_equals(i32::MIN + 1);
    }
}

pub static VLQ_LIMITS_SIGNED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlq_limits_signed_test_test_info() {
    *VLQ_LIMITS_SIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQLimitsSignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LimitsSigned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrVLQLimitsSignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQLimitsSignedTest>>(TestFactoryImplVtable::<
                    VLQLimitsSignedTest,
                >::new_vlq_limits_signed_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VLQLimitsSignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_LIMITS_SIGNED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsSignedTestVtable {
    pub destroy: unsafe fn(*mut VLQLimitsSignedTest),
    pub delete: unsafe fn(*mut VLQLimitsSignedTest),
    pub set_up: unsafe fn(*mut VLQLimitsSignedTest),
    pub tear_down: unsafe fn(*mut VLQLimitsSignedTest),
    pub test_body: unsafe fn(*mut VLQLimitsSignedTest),
    pub setup: unsafe fn(*mut VLQLimitsSignedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_LIMITS_SIGNED_TEST_VTABLE: rt::Const<(rt::VTable<VLQLimitsSignedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VLQLimitsSignedTestVtable {
            destroy: VLQLimitsSignedTest::destroy,
            delete: |p0| unsafe {
                VLQLimitsSignedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VLQLimitsSignedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQRandomTest {
    pub base: Test,
}

impl VLQRandomTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        for _ in 0..RANDOM_RUNS {
            test_vlq_unsigned_equals(RandomNumberGenerator::next_int_with_max(rng, i32::MAX) as u32);
        }
        for _ in 0..RANDOM_RUNS {
            test_vlq_equals(RandomNumberGenerator::next_int(rng));
        }
    }
}

pub static VLQ_RANDOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vlq_random_test_test_info() {
    *VLQ_RANDOM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVLQRandomTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VLQ".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Random".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrVLQRandomTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VLQRandomTest>>(
                    TestFactoryImplVtable::<VLQRandomTest>::new_vlq_random_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const RANDOM_RUNS: i32 = 50;

impl VLQRandomTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VLQ_RANDOM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQRandomTestVtable {
    pub destroy: unsafe fn(*mut VLQRandomTest),
    pub delete: unsafe fn(*mut VLQRandomTest),
    pub set_up: unsafe fn(*mut VLQRandomTest),
    pub tear_down: unsafe fn(*mut VLQRandomTest),
    pub test_body: unsafe fn(*mut VLQRandomTest),
    pub setup: unsafe fn(*mut VLQRandomTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VLQ_RANDOM_TEST_VTABLE: rt::Const<(rt::VTable<VLQRandomTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VLQRandomTestVtable {
        destroy: VLQRandomTest::destroy,
        delete: |p0| unsafe {
            VLQRandomTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VLQRandomTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
