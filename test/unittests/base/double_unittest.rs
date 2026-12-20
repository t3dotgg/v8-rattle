// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/base/double-unittest.cc

use crate::lib::memory::{
    UniquePtrDoubleTestAsDiyFpTest, UniquePtrDoubleTestAsNormalizedDiyFpTest, UniquePtrDoubleTestIsDenormalTest,
    UniquePtrDoubleTestIsInfiniteTest, UniquePtrDoubleTestIsSpecialTest, UniquePtrDoubleTestNextDoubleTest,
    UniquePtrDoubleTestNormalizedBoundariesTest, UniquePtrDoubleTestSignTest, UniquePtrDoubleTestUint64ConversionsTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, check_gt_2, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::numbers::diy_fp::DiyFp;
use crate::src::base::numbers::double::Double;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestUint64ConversionsTest {
    pub base: Test,
}

impl DoubleTestUint64ConversionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Start by checking the byte-order.
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let _cmp = cmp_eq_impl_f64(3512700564088504e-318, Double::from_usize(ordered).value());
        rt::check!(_cmp, v8_fatal, c"3512700564088504e-318 == Double(ordered).value()");
        let min_double64: usize = 1;
        let _cmp = cmp_eq_impl_f64(5e-324, Double::from_usize(min_double64).value());
        rt::check!(_cmp, v8_fatal, c"5e-324 == Double(min_double64).value()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        let _cmp = cmp_eq_impl_f64(f64::MAX, Double::from_usize(max_double64).value());
        rt::check!(_cmp, v8_fatal, c"1.7976931348623157e308 == Double(max_double64).value()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestUint64ConversionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Uint64Conversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrDoubleTestUint64ConversionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestUint64ConversionsTest>>(
                    TestFactoryImplVtable::<DoubleTestUint64ConversionsTest>::new_double_test_uint64_conversions_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestUint64ConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_UINT64_CONVERSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestUint64ConversionsTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestUint64ConversionsTest),
    pub delete: unsafe fn(*mut DoubleTestUint64ConversionsTest),
    pub set_up: unsafe fn(*mut DoubleTestUint64ConversionsTest),
    pub tear_down: unsafe fn(*mut DoubleTestUint64ConversionsTest),
    pub test_body: unsafe fn(*mut DoubleTestUint64ConversionsTest),
    pub setup: unsafe fn(*mut DoubleTestUint64ConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_UINT64_CONVERSIONS_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestUint64ConversionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestUint64ConversionsTestVtable {
            destroy: DoubleTestUint64ConversionsTest::destroy,
            delete: |p0| unsafe {
                DoubleTestUint64ConversionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestUint64ConversionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestAsDiyFpTest {
    pub base: Test,
}

impl DoubleTestAsDiyFpTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let mut diy_fp = Double::from_usize(ordered).as_diy_fp();
        check_eq!(0x12 - 0x3FF - 52, diy_fp.e(), c"0x12 - 0x3FF - 52 == diy_fp.e()");
        // The 52 mantissa bits, plus the implicit 1 in bit 52 as a UINT64.
        // NOLINT
        rt::check!(0x0013_4567_89AB_CDEF == diy_fp.f(), v8_fatal, c"0x0013'4567'89AB'CDEF == diy_fp.f()");
        let min_double64: usize = 1;
        diy_fp = Double::from_usize(min_double64).as_diy_fp();
        check_eq!(-0x3FF - 52 + 1, diy_fp.e(), c"-0x3FF - 52 + 1 == diy_fp.e()");
        // This is a denormal; so no hidden bit.
        let _cmp = cmp_eq_impl_i32_usize(1, diy_fp.f());
        rt::check!(_cmp, v8_fatal, c"1 == diy_fp.f()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::from_usize(max_double64).as_diy_fp();
        check_eq!(0x7FE - 0x3FF - 52, diy_fp.e(), c"0x7FE - 0x3FF - 52 == diy_fp.e()");
        // NOLINT
        rt::check!(0x001F_FFFF_FFFF_FFFF == diy_fp.f(), v8_fatal, c"0x001F'FFFF'FFFF'FFFF == diy_fp.f()");
    }
}

pub static DOUBLE_TEST_AS_DIY_FP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_as_diy_fp_test_test_info() {
    *DOUBLE_TEST_AS_DIY_FP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestAsDiyFpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsDiyFp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrDoubleTestAsDiyFpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestAsDiyFpTest>>(TestFactoryImplVtable::<
                    DoubleTestAsDiyFpTest,
                >::new_double_test_as_diy_fp_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestAsDiyFpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_AS_DIY_FP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestAsDiyFpTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestAsDiyFpTest),
    pub delete: unsafe fn(*mut DoubleTestAsDiyFpTest),
    pub set_up: unsafe fn(*mut DoubleTestAsDiyFpTest),
    pub tear_down: unsafe fn(*mut DoubleTestAsDiyFpTest),
    pub test_body: unsafe fn(*mut DoubleTestAsDiyFpTest),
    pub setup: unsafe fn(*mut DoubleTestAsDiyFpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_AS_DIY_FP_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestAsDiyFpTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestAsDiyFpTestVtable {
            destroy: DoubleTestAsDiyFpTest::destroy,
            delete: |p0| unsafe {
                DoubleTestAsDiyFpTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestAsDiyFpTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestAsNormalizedDiyFpTest {
    pub base: Test,
}

impl DoubleTestAsNormalizedDiyFpTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ordered: usize = 0x0123_4567_89AB_CDEF;
        let mut diy_fp = Double::from_usize(ordered).as_normalized_diy_fp();
        check_eq!(0x12 - 0x3FF - 52 - 11, diy_fp.e(), c"0x12 - 0x3FF - 52 - 11 == diy_fp.e()");
        // NOLINT
        rt::check!(
            0x0013_4567_89AB_CDEF << 11 == diy_fp.f(),
            v8_fatal,
            c"(uint64_t{0x0013'4567'89AB'CDEF} << 11) == diy_fp.f()"
        );
        let min_double64: usize = 1;
        diy_fp = Double::from_usize(min_double64).as_normalized_diy_fp();
        check_eq!(-0x3FF - 52 + 1 - 63, diy_fp.e(), c"-0x3FF - 52 + 1 - 63 == diy_fp.e()");
        // This is a denormal; so no hidden bit.
        // NOLINT
        rt::check!(0x8000_0000_0000_0000 == diy_fp.f(), v8_fatal, c"0x8000'0000'0000'0000 == diy_fp.f()");
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::from_usize(max_double64).as_normalized_diy_fp();
        check_eq!(0x7FE - 0x3FF - 52 - 11, diy_fp.e(), c"0x7FE - 0x3FF - 52 - 11 == diy_fp.e()");
        check!(0x001F_FFFF_FFFF_FFFF << 11 == diy_fp.f(), c"(uint64_t{0x001F'FFFF'FFFF'FFFF} << 11) == diy_fp.f()");
    }
}

pub static DOUBLE_TEST_AS_NORMALIZED_DIY_FP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_as_normalized_diy_fp_test_test_info() {
    *DOUBLE_TEST_AS_NORMALIZED_DIY_FP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestAsNormalizedDiyFpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsNormalizedDiyFp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrDoubleTestAsNormalizedDiyFpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestAsNormalizedDiyFpTest>>(
                    TestFactoryImplVtable::<DoubleTestAsNormalizedDiyFpTest>::new_double_test_as_normalized_diy_fp_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestAsNormalizedDiyFpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_AS_NORMALIZED_DIY_FP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestAsNormalizedDiyFpTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest),
    pub delete: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest),
    pub set_up: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest),
    pub tear_down: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest),
    pub test_body: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest),
    pub setup: unsafe fn(*mut DoubleTestAsNormalizedDiyFpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_AS_NORMALIZED_DIY_FP_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleTestAsNormalizedDiyFpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleTestAsNormalizedDiyFpTestVtable {
        destroy: DoubleTestAsNormalizedDiyFpTest::destroy,
        delete: |p0| unsafe {
            DoubleTestAsNormalizedDiyFpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleTestAsNormalizedDiyFpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsDenormalTest {
    pub base: Test,
}

impl DoubleTestIsDenormalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let min_double64: usize = 1;
        check!(Double::from_usize(min_double64).is_denormal(), c"Double(min_double64).IsDenormal()");
        let mut bits: usize = 0x000F_FFFF_FFFF_FFFF;
        check!(Double::from_usize(bits).is_denormal(), c"Double(bits).IsDenormal()");
        bits = 0x0010_0000_0000_0000;
        check!(!Double::from_usize(bits).is_denormal(), c"!Double(bits).IsDenormal()");
    }
}

pub static DOUBLE_TEST_IS_DENORMAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_is_denormal_test_test_info() {
    *DOUBLE_TEST_IS_DENORMAL_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDoubleTestIsDenormalTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"IsDenormal".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        91,
                    );
                    t_2.live()
                },
                get_type_id_test(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    91,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    91,
                ),
                UniquePtrDoubleTestIsDenormalTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestIsDenormalTest>>(
                        TestFactoryImplVtable::<DoubleTestIsDenormalTest>::new_double_test_is_denormal_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleTestIsDenormalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_IS_DENORMAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsDenormalTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestIsDenormalTest),
    pub delete: unsafe fn(*mut DoubleTestIsDenormalTest),
    pub set_up: unsafe fn(*mut DoubleTestIsDenormalTest),
    pub tear_down: unsafe fn(*mut DoubleTestIsDenormalTest),
    pub test_body: unsafe fn(*mut DoubleTestIsDenormalTest),
    pub setup: unsafe fn(*mut DoubleTestIsDenormalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_IS_DENORMAL_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestIsDenormalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestIsDenormalTestVtable {
            destroy: DoubleTestIsDenormalTest::destroy,
            delete: |p0| unsafe {
                DoubleTestIsDenormalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestIsDenormalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsSpecialTest {
    pub base: Test,
}

impl DoubleTestIsSpecialTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(Double::new(f64::INFINITY).is_special(), c"Double(V8_INFINITY).IsSpecial()");
        check!(Double::new(-f64::INFINITY).is_special(), c"Double(-V8_INFINITY).IsSpecial()");
        check!(Double::new(f64::NAN).is_special(), c"Double(std::numeric_limits<double>::quiet_NaN()).IsSpecial()");
        let bits: usize = 0xFFF1_2345_0000_0000;
        check!(Double::from_usize(bits).is_special(), c"Double(bits).IsSpecial()");
        // Denormals are not special:
        check!(!Double::new(5e-324).is_special(), c"!Double(5e-324).IsSpecial()");
        check!(!Double::new(-5e-324).is_special(), c"!Double(-5e-324).IsSpecial()");
        // And some random numbers:
        check!(!Double::new(0.0).is_special(), c"!Double(0.0).IsSpecial()");
        check!(!Double::new(-0.0).is_special(), c"!Double(-0.0).IsSpecial()");
        check!(!Double::new(1.0).is_special(), c"!Double(1.0).IsSpecial()");
        check!(!Double::new(-1.0).is_special(), c"!Double(-1.0).IsSpecial()");
        check!(!Double::new(1000000.0).is_special(), c"!Double(1000000.0).IsSpecial()");
        check!(!Double::new(-1000000.0).is_special(), c"!Double(-1000000.0).IsSpecial()");
        check!(!Double::new(1e23).is_special(), c"!Double(1e23).IsSpecial()");
        check!(!Double::new(-1e23).is_special(), c"!Double(-1e23).IsSpecial()");
        check!(!Double::new(f64::MAX).is_special(), c"!Double(1.7976931348623157e308).IsSpecial()");
        check!(!Double::new(-f64::MAX).is_special(), c"!Double(-1.7976931348623157e308).IsSpecial()");
    }
}

pub static DOUBLE_TEST_IS_SPECIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_is_special_test_test_info() {
    *DOUBLE_TEST_IS_SPECIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestIsSpecialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsSpecial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrDoubleTestIsSpecialTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<DoubleTestIsSpecialTest>>(TestFactoryImplVtable::<
                        DoubleTestIsSpecialTest,
                    >::new_double_test_is_special_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestIsSpecialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_IS_SPECIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsSpecialTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestIsSpecialTest),
    pub delete: unsafe fn(*mut DoubleTestIsSpecialTest),
    pub set_up: unsafe fn(*mut DoubleTestIsSpecialTest),
    pub tear_down: unsafe fn(*mut DoubleTestIsSpecialTest),
    pub test_body: unsafe fn(*mut DoubleTestIsSpecialTest),
    pub setup: unsafe fn(*mut DoubleTestIsSpecialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_IS_SPECIAL_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestIsSpecialTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestIsSpecialTestVtable {
            destroy: DoubleTestIsSpecialTest::destroy,
            delete: |p0| unsafe {
                DoubleTestIsSpecialTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestIsSpecialTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsInfiniteTest {
    pub base: Test,
}

impl DoubleTestIsInfiniteTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(Double::new(f64::INFINITY).is_infinite(), c"Double(V8_INFINITY).IsInfinite()");
        check!(Double::new(-f64::INFINITY).is_infinite(), c"Double(-V8_INFINITY).IsInfinite()");
        check!(!Double::new(f64::NAN).is_infinite(), c"!Double(std::numeric_limits<double>::quiet_NaN()).IsInfinite()");
        check!(!Double::new(0.0).is_infinite(), c"!Double(0.0).IsInfinite()");
        check!(!Double::new(-0.0).is_infinite(), c"!Double(-0.0).IsInfinite()");
        check!(!Double::new(1.0).is_infinite(), c"!Double(1.0).IsInfinite()");
        check!(!Double::new(-1.0).is_infinite(), c"!Double(-1.0).IsInfinite()");
        let min_double64: usize = 1;
        check!(!Double::from_usize(min_double64).is_infinite(), c"!Double(min_double64).IsInfinite()");
    }
}

pub static DOUBLE_TEST_IS_INFINITE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_is_infinite_test_test_info() {
    *DOUBLE_TEST_IS_INFINITE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDoubleTestIsInfiniteTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"IsInfinite".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        122,
                    );
                    t_2.live()
                },
                get_type_id_test(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    122,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    122,
                ),
                UniquePtrDoubleTestIsInfiniteTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestIsInfiniteTest>>(
                        TestFactoryImplVtable::<DoubleTestIsInfiniteTest>::new_double_test_is_infinite_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleTestIsInfiniteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_IS_INFINITE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestIsInfiniteTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestIsInfiniteTest),
    pub delete: unsafe fn(*mut DoubleTestIsInfiniteTest),
    pub set_up: unsafe fn(*mut DoubleTestIsInfiniteTest),
    pub tear_down: unsafe fn(*mut DoubleTestIsInfiniteTest),
    pub test_body: unsafe fn(*mut DoubleTestIsInfiniteTest),
    pub setup: unsafe fn(*mut DoubleTestIsInfiniteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_IS_INFINITE_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestIsInfiniteTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestIsInfiniteTestVtable {
            destroy: DoubleTestIsInfiniteTest::destroy,
            delete: |p0| unsafe {
                DoubleTestIsInfiniteTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestIsInfiniteTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestSignTest {
    pub base: Test,
}

impl DoubleTestSignTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(1, Double::new(1.0).sign(), c"1 == Double(1.0).Sign()");
        check_eq!(1, Double::new(f64::INFINITY).sign(), c"1 == Double(std::numeric_limits<double>::infinity()).Sign()");
        check_eq!(
            -1,
            Double::new(-f64::INFINITY).sign(),
            c"-1 == Double(-std::numeric_limits<double>::infinity()).Sign()"
        );
        check_eq!(1, Double::new(0.0).sign(), c"1 == Double(0.0).Sign()");
        check_eq!(-1, Double::new(-0.0).sign(), c"-1 == Double(-0.0).Sign()");
        let min_double64: usize = 1;
        check_eq!(1, Double::from_usize(min_double64).sign(), c"1 == Double(min_double64).Sign()");
    }
}

pub static DOUBLE_TEST_SIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_sign_test_test_info() {
    *DOUBLE_TEST_SIGN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestSignTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrDoubleTestSignTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestSignTest>>(TestFactoryImplVtable::<
                    DoubleTestSignTest,
                >::new_double_test_sign_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestSignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_SIGN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestSignTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestSignTest),
    pub delete: unsafe fn(*mut DoubleTestSignTest),
    pub set_up: unsafe fn(*mut DoubleTestSignTest),
    pub tear_down: unsafe fn(*mut DoubleTestSignTest),
    pub test_body: unsafe fn(*mut DoubleTestSignTest),
    pub setup: unsafe fn(*mut DoubleTestSignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_SIGN_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestSignTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestSignTestVtable {
            destroy: DoubleTestSignTest::destroy,
            delete: |p0| unsafe {
                DoubleTestSignTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestSignTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestNormalizedBoundariesTest {
    pub base: Test,
}

impl DoubleTestNormalizedBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut boundary_plus = DiyFp::new();
        let mut boundary_minus = DiyFp::new();
        let mut diy_fp = Double::new(1.5).as_normalized_diy_fp();
        Double::new(1.5).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        // 1.5 does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
        diy_fp = Double::new(1.0).as_normalized_diy_fp();
        Double::new(1.0).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        // 1.0 does have a significand of the form 2^p (for some p).
        // Therefore its lower boundary is twice as close as the upper boundary.
        check_gt_2!(
            boundary_plus.f().wrapping_sub(diy_fp.f()),
            diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"boundary_plus.f() - diy_fp.f() > diy_fp.f() - boundary_minus.f()"
        );
        check!(
            (1i32 << 9) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(1 << 9) == diy_fp.f() - boundary_minus.f()"
        );
        check!(
            (1i32 << 10) as usize == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"(1 << 10) == boundary_plus.f() - diy_fp.f()"
        );
        let min_double64: usize = 1;
        diy_fp = Double::from_usize(min_double64).as_normalized_diy_fp();
        Double::from_usize(min_double64).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        // min-value does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        // Denormals have their boundaries much closer.
        check!(
            1 << 62 == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(static_cast<uint64_t>(1) << 62) == diy_fp.f() - boundary_minus.f()"
        );
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        diy_fp = Double::from_usize(smallest_normal64).as_normalized_diy_fp();
        Double::from_usize(smallest_normal64).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        // Even though the significand is of the form 2^p (for some p), its boundaries
        // are at the same distance. (This is the only exception).
        check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        diy_fp = Double::from_usize(largest_denormal64).as_normalized_diy_fp();
        Double::from_usize(largest_denormal64).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        check!(
            (1i32 << 11) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(1 << 11) == diy_fp.f() - boundary_minus.f()"
        );
        let max_double64: usize = 0x7FEF_FFFF_FFFF_FFFF;
        diy_fp = Double::from_usize(max_double64).as_normalized_diy_fp();
        Double::from_usize(max_double64).normalized_boundaries(&raw mut boundary_minus, &raw mut boundary_plus);
        check_eq!(diy_fp.e(), boundary_minus.e(), c"diy_fp.e() == boundary_minus.e()");
        check_eq!(diy_fp.e(), boundary_plus.e(), c"diy_fp.e() == boundary_plus.e()");
        // max-value does not have a significand of the form 2^p (for some p).
        // Therefore its boundaries are at the same distance.
        check!(
            diy_fp.f().wrapping_sub(boundary_minus.f()) == boundary_plus.f().wrapping_sub(diy_fp.f()),
            c"diy_fp.f() - boundary_minus.f() == boundary_plus.f() - diy_fp.f()"
        );
        check!(
            (1i32 << 10) as usize == diy_fp.f().wrapping_sub(boundary_minus.f()),
            c"(1 << 10) == diy_fp.f() - boundary_minus.f()"
        );
    }
}

pub static DOUBLE_TEST_NORMALIZED_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_normalized_boundaries_test_test_info() {
    *DOUBLE_TEST_NORMALIZED_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDoubleTestNormalizedBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NormalizedBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrDoubleTestNormalizedBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestNormalizedBoundariesTest>>(TestFactoryImplVtable::<DoubleTestNormalizedBoundariesTest>::new_double_test_normalized_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DoubleTestNormalizedBoundariesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_NORMALIZED_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestNormalizedBoundariesTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestNormalizedBoundariesTest),
    pub delete: unsafe fn(*mut DoubleTestNormalizedBoundariesTest),
    pub set_up: unsafe fn(*mut DoubleTestNormalizedBoundariesTest),
    pub tear_down: unsafe fn(*mut DoubleTestNormalizedBoundariesTest),
    pub test_body: unsafe fn(*mut DoubleTestNormalizedBoundariesTest),
    pub setup: unsafe fn(*mut DoubleTestNormalizedBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_NORMALIZED_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<DoubleTestNormalizedBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DoubleTestNormalizedBoundariesTestVtable {
        destroy: DoubleTestNormalizedBoundariesTest::destroy,
        delete: |p0| unsafe {
            DoubleTestNormalizedBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoubleTestNormalizedBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestNextDoubleTest {
    pub base: Test,
}

impl DoubleTestNextDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_f64(4e-324, Double::new(0.0).next_double());
        rt::check!(_cmp, v8_fatal, c"4e-324 == Double(0.0).NextDouble()");
        let _cmp = cmp_eq_impl_f64(0.0, Double::new(-0.0).next_double());
        rt::check!(_cmp, v8_fatal, c"0.0 == Double(-0.0).NextDouble()");
        let _cmp = cmp_eq_impl_f64(-0.0, Double::new(-4e-324).next_double());
        rt::check!(_cmp, v8_fatal, c"-0.0 == Double(-4e-324).NextDouble()");
        let d0 = Double::new(-4e-324);
        let d1 = Double::new(d0.next_double());
        let d2 = Double::new(d1.next_double());
        let _cmp = cmp_eq_impl_f64(-0.0, d1.value());
        rt::check!(_cmp, v8_fatal, c"-0.0 == d1.value()");
        let _cmp = cmp_eq_impl_f64(0.0, d2.value());
        rt::check!(_cmp, v8_fatal, c"0.0 == d2.value()");
        let _cmp = cmp_eq_impl_f64(4e-324, d2.next_double());
        rt::check!(_cmp, v8_fatal, c"4e-324 == d2.NextDouble()");
        let _cmp = cmp_eq_impl_f64(-f64::MAX, Double::new(-f64::INFINITY).next_double());
        rt::check!(
            _cmp,
            v8_fatal,
            c"-1.7976931348623157e308 == Double(-std::numeric_limits<double>::infinity()).NextDouble()"
        );
        let _cmp = cmp_eq_impl_f64(f64::INFINITY, Double::from_usize(0x7FEF_FFFF_FFFF_FFFF).next_double());
        rt::check!(
            _cmp,
            v8_fatal,
            c"std::numeric_limits<double>::infinity() == Double(uint64_t{0x7FEF'FFFF'FFFF'FFFF}).NextDouble()"
        );
    }
}

pub static DOUBLE_TEST_NEXT_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_double_test_next_double_test_test_info() {
    *DOUBLE_TEST_NEXT_DOUBLE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDoubleTestNextDoubleTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DoubleTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"NextDouble".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        208,
                    );
                    t_2.live()
                },
                get_type_id_test(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    208,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/double-unittest.cc".as_ptr(),
                    208,
                ),
                UniquePtrDoubleTestNextDoubleTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DoubleTestNextDoubleTest>>(
                        TestFactoryImplVtable::<DoubleTestNextDoubleTest>::new_double_test_next_double_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DoubleTestNextDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DOUBLE_TEST_NEXT_DOUBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleTestNextDoubleTestVtable {
    pub destroy: unsafe fn(*mut DoubleTestNextDoubleTest),
    pub delete: unsafe fn(*mut DoubleTestNextDoubleTest),
    pub set_up: unsafe fn(*mut DoubleTestNextDoubleTest),
    pub tear_down: unsafe fn(*mut DoubleTestNextDoubleTest),
    pub test_body: unsafe fn(*mut DoubleTestNextDoubleTest),
    pub setup: unsafe fn(*mut DoubleTestNextDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLE_TEST_NEXT_DOUBLE_TEST_VTABLE: rt::Const<(rt::VTable<DoubleTestNextDoubleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DoubleTestNextDoubleTestVtable {
            destroy: DoubleTestNextDoubleTest::destroy,
            delete: |p0| unsafe {
                DoubleTestNextDoubleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DoubleTestNextDoubleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
