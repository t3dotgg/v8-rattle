// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vlq-unittest.cc

use std::ptr;
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrVLQLimitsSignedTest, UniquePtrVLQLimitsUnsignedTest, UniquePtrVLQNegativeTest, UniquePtrVLQPositiveTest,
    UniquePtrVLQRandomTest, UniquePtrVLQUnsignedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vlq::{vlq_decode, vlq_decode_unsigned_str, vlq_encode_unsigned_u8};
use crate::test_::unittests::copies::src::base::vlq::vlq_encode_u8;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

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
    rt::scoped!(vector<u8, allocator<u8>>, buffer = vector::<u8, allocator<u8>>::new());
    vlq_encode_unsigned_u8(buffer.p(), value);
    let data_start = buffer.data_mut();
    let mut index: i32 = 0;
    let expected_bytes_used = self::expected_bytes_used(value as isize, false);
    expect_eq!(
        Ptr::to(&mut buffer.size()),
        Ptr::to(&mut (expected_bytes_used as usize)),
        usize,
        usize,
        c"buffer.size()",
        c"static_cast<size_t>(expected_bytes_used)",
        c"../../test/unittests/base/vlq-unittest.cc",
        36
    );
    expect_eq_3!(
        value.p(),
        Ptr::to(&mut vlq_decode_unsigned_str(data_start, index.p())),
        c"value",
        c"VLQDecodeUnsigned(data_start, &index)",
        c"../../test/unittests/base/vlq-unittest.cc",
        37
    );
    expect_eq_2!(
        index.p(),
        expected_bytes_used.p(),
        i32,
        i32,
        c"index",
        c"expected_bytes_used",
        c"../../test/unittests/base/vlq-unittest.cc",
        38
    );
}

pub unsafe fn test_vlq_equals(value: i32) {
    rt::scoped!(vector<u8, allocator<u8>>, buffer = vector::<u8, allocator<u8>>::new());
    vlq_encode_u8(buffer.p(), value);
    let data_start = buffer.data_mut();
    let mut index: i32 = 0;
    let expected_bytes_used = self::expected_bytes_used(value as isize, true);
    expect_eq!(
        Ptr::to(&mut buffer.size()),
        Ptr::to(&mut (expected_bytes_used as usize)),
        usize,
        usize,
        c"buffer.size()",
        c"static_cast<size_t>(expected_bytes_used)",
        c"../../test/unittests/base/vlq-unittest.cc",
        47
    );
    expect_eq!(
        value.p(),
        Ptr::to(&mut vlq_decode(data_start, index.p())),
        i32,
        i32,
        c"value",
        c"VLQDecode(data_start, &index)",
        c"../../test/unittests/base/vlq-unittest.cc",
        48
    );
    expect_eq_2!(
        index.p(),
        expected_bytes_used.p(),
        i32,
        i32,
        c"index",
        c"expected_bytes_used",
        c"../../test/unittests/base/vlq-unittest.cc",
        49
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQUnsignedTest {
    pub base: Test,
}

rt::derives!(VLQUnsignedTest, base: Test);

impl VLQUnsignedTest {
    pub unsafe fn test_body(&self) {
        test_vlq_unsigned_equals(0);
        test_vlq_unsigned_equals(1);
        test_vlq_unsigned_equals(63);
        test_vlq_unsigned_equals(64);
        test_vlq_unsigned_equals(127);
        test_vlq_unsigned_equals(255);
        test_vlq_unsigned_equals(256);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unsigned".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    52,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 52),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 52),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQUnsignedTest>(
                    TestFactoryImpl::<VLQUnsignedTest>::new_vlq_unsigned_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VLQUnsignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_UNSIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VLQUnsignedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQPositiveTest {
    pub base: Test,
}

rt::derives!(VLQPositiveTest, base: Test);

impl VLQPositiveTest {
    pub unsafe fn test_body(&self) {
        test_vlq_equals(0);
        test_vlq_equals(1);
        test_vlq_equals(63);
        test_vlq_equals(64);
        test_vlq_equals(127);
        test_vlq_equals(255);
        test_vlq_equals(256);
    }
}

pub static VLQ_POSITIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vlq_positive_test_test_info() {
    *VLQ_POSITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"Positive".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    62,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 62),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 62),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQPositiveTest>(
                    TestFactoryImpl::<VLQPositiveTest>::new_vlq_positive_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VLQPositiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_POSITIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VLQPositiveTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQNegativeTest {
    pub base: Test,
}

rt::derives!(VLQNegativeTest, base: Test);

impl VLQNegativeTest {
    pub unsafe fn test_body(&self) {
        test_vlq_equals(-1);
        test_vlq_equals(-63);
        test_vlq_equals(-64);
        test_vlq_equals(-127);
        test_vlq_equals(-255);
        test_vlq_equals(-256);
    }
}

pub static VLQ_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vlq_negative_test_test_info() {
    *VLQ_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"Negative".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    72,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 72),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 72),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQNegativeTest>(
                    TestFactoryImpl::<VLQNegativeTest>::new_vlq_negative_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VLQNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VLQNegativeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsUnsignedTest {
    pub base: Test,
}

rt::derives!(VLQLimitsUnsignedTest, base: Test);

impl VLQLimitsUnsignedTest {
    pub unsafe fn test_body(&self) {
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

pub static VLQ_LIMITS_UNSIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vlq_limits_unsigned_test_test_info() {
    *VLQ_LIMITS_UNSIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"LimitsUnsigned".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 81),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 81),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQLimitsUnsignedTest>(TestFactoryImpl::<
                    VLQLimitsUnsignedTest,
                >::new_vlq_limits_unsigned_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VLQLimitsUnsignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_LIMITS_UNSIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: VLQLimitsUnsignedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQLimitsSignedTest {
    pub base: Test,
}

rt::derives!(VLQLimitsSignedTest, base: Test);

impl VLQLimitsSignedTest {
    pub unsafe fn test_body(&self) {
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

pub static VLQ_LIMITS_SIGNED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vlq_limits_signed_test_test_info() {
    *VLQ_LIMITS_SIGNED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"LimitsSigned".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    92,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 92),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 92),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQLimitsSignedTest>(
                    TestFactoryImpl::<VLQLimitsSignedTest>::new_vlq_limits_signed_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VLQLimitsSignedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_LIMITS_SIGNED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: VLQLimitsSignedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VLQRandomTest {
    pub base: Test,
}

rt::derives!(VLQRandomTest, base: Test);

impl VLQRandomTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        for _ in 0..RANDOM_RUNS {
            test_vlq_unsigned_equals(rng.next_int_with_max(i32::MAX) as u32);
        }
        for _ in 0..RANDOM_RUNS {
            test_vlq_equals(rng.next_int());
        }
    }
}

pub static VLQ_RANDOM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vlq_random_test_test_info() {
    *VLQ_RANDOM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VLQ".p(), rt::zeroed!(allocator<i8>))).0),
            c"Random".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vlq-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    111,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vlq-unittest.cc".p(), 111),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vlq-unittest.cc".p(),
                111,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVLQRandomTest>(
                    TestFactoryImpl::<VLQRandomTest>::new_vlq_random_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const RANDOM_RUNS: i32 = 50;

impl VLQRandomTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VLQ_RANDOM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VLQRandomTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
