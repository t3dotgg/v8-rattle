// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/builtins/builtins-math-unittest.cc

use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3567, unique_ptr_3e04, unique_ptr_7264, unique_ptr_7578, unique_ptr_ae4a,
    unique_ptr_b58e, unique_ptr_b81f, unique_ptr_bee8, unique_ptr_cd10, unique_ptr_fd30,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_f64;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numbers::bignum::Bignum;
use crate::src::base::numbers::double::Double;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_math_xsum::Xsum;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
    FLAGS_gtest_random_seed, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumSimpleSum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumSimpleSum_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumSimpleSum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumSimpleSum_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_XsumSimpleSum_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_XsumSimpleSum_Test_vtable {
            destroy: MathXsumTest_XsumSimpleSum_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_XsumSimpleSum_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_XsumSimpleSum_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_XsumSimpleSum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumSimpleSum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, 1.0);
        Xsum::Add_f64(acc, 2.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"3.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &3.0,
                &Xsum::Round(acc),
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MathXsumTest_XsumSimpleSum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumSimpleSum_Test_test_info_() {
    *MathXsumTest_XsumSimpleSum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae4a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumSimpleSum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_ae4a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumSimpleSum_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumSimpleSum_Test,
                >::internal_new_7b5ee(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumSimpleSum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumPreciseSum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumPreciseSum_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumPreciseSum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumPreciseSum_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_XsumPreciseSum_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_XsumPreciseSum_Test_vtable {
            destroy: MathXsumTest_XsumPreciseSum_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_XsumPreciseSum_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_XsumPreciseSum_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_XsumPreciseSum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumPreciseSum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, 1e100);
        Xsum::Add_f64(acc, 1.0);
        Xsum::Add_f64(acc, -1e100);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"1.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &1.0,
                &Xsum::Round(acc),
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MathXsumTest_XsumPreciseSum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumPreciseSum_Test_test_info_() {
    *MathXsumTest_XsumPreciseSum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b81f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumPreciseSum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_b81f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumPreciseSum_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumPreciseSum_Test,
                >::internal_new_4361e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumPreciseSum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumManyAdds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumManyAdds_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumManyAdds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumManyAdds_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_XsumManyAdds_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_XsumManyAdds_Test_vtable {
            destroy: MathXsumTest_XsumManyAdds_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_XsumManyAdds_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_XsumManyAdds_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_XsumManyAdds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumManyAdds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        for _ in 0..1000i32 {
            Xsum::Add_f64(acc, 1.0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"1000.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &1000.0,
                &Xsum::Round(acc),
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MathXsumTest_XsumManyAdds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumManyAdds_Test_test_info_() {
    *MathXsumTest_XsumManyAdds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7578);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumManyAdds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_7578::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumManyAdds_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumManyAdds_Test,
                >::internal_new_6f1e3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumManyAdds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumInfinity_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumInfinity_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumInfinity_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumInfinity_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumInfinity_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumInfinity_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumInfinity_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumInfinity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumInfinity_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_XsumInfinity_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_XsumInfinity_Test_vtable {
            destroy: MathXsumTest_XsumInfinity_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_XsumInfinity_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_XsumInfinity_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_XsumInfinity_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumInfinity_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, f64::INFINITY);
        Xsum::Add_f64(acc, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                c"acc.Round()".as_ptr(),
                &f64::INFINITY,
                &Xsum::Round(acc),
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        rt::local!(acc2, Xsum);
        Xsum::ctor(acc2);
        Xsum::Add_f64(acc2, -f64::INFINITY);
        Xsum::Add_f64(acc2, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"-std::numeric_limits<double>::infinity()".as_ptr(),
                c"acc2.Round()".as_ptr(),
                &-f64::INFINITY,
                &Xsum::Round(acc2),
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static MathXsumTest_XsumInfinity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumInfinity_Test_test_info_() {
    *MathXsumTest_XsumInfinity_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd10);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumInfinity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_cd10::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumInfinity_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumInfinity_Test,
                >::internal_new_96b4f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumInfinity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumNaN_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumNaN_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumNaN_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumNaN_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumNaN_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumNaN_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumNaN_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumNaN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumNaN_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_XsumNaN_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_XsumNaN_Test_vtable {
            destroy: MathXsumTest_XsumNaN_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_XsumNaN_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_XsumNaN_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_XsumNaN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumNaN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, f64::NAN);
        Xsum::Add_f64(acc, 1.0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(isnan_f64(Xsum::Round(acc))),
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
                            __data_: c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(acc.Round())".as_ptr(),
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

pub static MathXsumTest_XsumNaN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumNaN_Test_test_info_() {
    *MathXsumTest_XsumNaN_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e04);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_3e04::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumNaN_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumNaN_Test,
                >::internal_new_27684(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumNaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumInfMinusInf_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_XsumInfMinusInf_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test),
    pub delete: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_XsumInfMinusInf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_XsumInfMinusInf_Test_VTABLE: rt::Const<
    (rt::VTable<MathXsumTest_XsumInfMinusInf_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTest_XsumInfMinusInf_Test_vtable {
        destroy: MathXsumTest_XsumInfMinusInf_Test::dtor,
        delete: |p0| unsafe {
            MathXsumTest_XsumInfMinusInf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MathXsumTest_XsumInfMinusInf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MathXsumTest_XsumInfMinusInf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_XsumInfMinusInf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, f64::INFINITY);
        Xsum::Add_f64(acc, -f64::INFINITY);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(isnan_f64(Xsum::Round(acc))),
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
                            __data_: c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(acc.Round())".as_ptr(),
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

pub static MathXsumTest_XsumInfMinusInf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_XsumInfMinusInf_Test_test_info_() {
    *MathXsumTest_XsumInfMinusInf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bee8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"XsumInfMinusInf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_bee8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_XsumInfMinusInf_Test>>(TestFactoryImpl::<
                    MathXsumTest_XsumInfMinusInf_Test,
                >::internal_new_0cc0f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_XsumInfMinusInf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_ReproFailure_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_ReproFailure_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_ReproFailure_Test),
    pub delete: unsafe fn(*mut MathXsumTest_ReproFailure_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_ReproFailure_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_ReproFailure_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_ReproFailure_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_ReproFailure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_ReproFailure_Test_VTABLE: rt::Const<(rt::VTable<MathXsumTest_ReproFailure_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTest_ReproFailure_Test_vtable {
            destroy: MathXsumTest_ReproFailure_Test::dtor,
            delete: |p0| unsafe {
                MathXsumTest_ReproFailure_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MathXsumTest_ReproFailure_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MathXsumTest_ReproFailure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_ReproFailure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        rt::local!(inputs, vector_f64);
        vector_f64::__Cr_ctor_T_494ed(
            inputs,
            initializer_list::<f64> {
                __begin_: &[
                    -1.1442589134409902e+308f64,
                    9.593842098384855e+138,
                    4.494232837155791e+307,
                    -1.3482698511467367e+308,
                    4.494232837155792e+307,
                ] as *const [f64; 5] as *const f64,
                __size_: 5,
            },
        );
        let _inputs = rt::guard(inputs);
        for d in rt::values(vector_f64::begin(inputs).__i_, vector_f64::end(inputs).__i_) {
            Xsum::Add_f64(acc, d);
        }
        // Expected: -1.5936821971565685e+308
        let expected: f64 = -1.5936821971565685e+308;
        let result = Xsum::Round(acc);
        if result != expected {
            rt::printf(c"Expected: %.20e\n".as_ptr(), rt::va!(expected));
            rt::printf(c"Actual:   %.20e\n".as_ptr(), rt::va!(result));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
                &raw const result,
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MathXsumTest_ReproFailure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_ReproFailure_Test_test_info_() {
    *MathXsumTest_ReproFailure_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReproFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_fd30::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_ReproFailure_Test>>(TestFactoryImpl::<
                    MathXsumTest_ReproFailure_Test,
                >::internal_new_29fee(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_ReproFailure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_RoundingEdgeCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_RoundingEdgeCases_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test),
    pub delete: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_RoundingEdgeCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_RoundingEdgeCases_Test_VTABLE: rt::Const<(
    rt::VTable<MathXsumTest_RoundingEdgeCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTest_RoundingEdgeCases_Test_vtable {
        destroy: MathXsumTest_RoundingEdgeCases_Test::dtor,
        delete: |p0| unsafe {
            MathXsumTest_RoundingEdgeCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MathXsumTest_RoundingEdgeCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MathXsumTest_RoundingEdgeCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_RoundingEdgeCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test rounding to nearest, ties to even.
        let check = MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda { _empty: 0 };
        let one: f64 = 1.0;
        let ulp = pow_f64_i32_0(2.0, -52); // ULP at 1.0
        let half_ulp = pow_f64_i32_0(2.0, -53);
        let tiny = pow_f64_i32_0(2.0, -100);
        // Positive ties to even
        // 1.0 (mantissa ...00) + 0.5 ULP -> 1.0 (Round down to even)
        MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda::call(&raw const check, one, half_ulp, one);
        // (1.0 + ULP) (mantissa ...01) + 0.5 ULP -> 1.0 + 2*ULP (Round up to even)
        MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda::call(
            &raw const check,
            one + ulp,
            half_ulp,
            one + 2.0 * ulp,
        );
        // Negative ties to even
        // -1.0 - 0.5 ULP -> -1.0
        MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda::call(&raw const check, -one, -half_ulp, -one);
        // -(1.0 + ULP) - 0.5 ULP -> -(1.0 + 2*ULP)
        MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda::call(
            &raw const check,
            -(one + ulp),
            -half_ulp,
            -(one + 2.0 * ulp),
        );
        // Positive with sticky bit (should round away / up)
        // 1.0 + 0.5 ULP + eps -> 1.0 + ULP
        // We can't easily add (half_ulp + tiny) as one double if tiny is too small.
        // Add them separately.
        {
            rt::local!(acc, Xsum);
            Xsum::ctor(acc);
            Xsum::Add_f64(acc, one);
            Xsum::Add_f64(acc, half_ulp);
            Xsum::Add_f64(acc, tiny);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"one + ulp".as_ptr(),
                    c"acc.Round()".as_ptr(),
                    &(one + ulp),
                    &Xsum::Round(acc),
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
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // Negative with sticky bit (should round away / down magnitude)
        // -1.0 - 0.5 ULP - eps -> -1.0 - ULP
        {
            rt::local!(acc, Xsum);
            Xsum::ctor(acc);
            Xsum::Add_f64(acc, -one);
            Xsum::Add_f64(acc, -half_ulp);
            Xsum::Add_f64(acc, -tiny);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_f64_f64(
                    &raw mut gtest_ar,
                    c"-(one + ulp)".as_ptr(),
                    c"acc.Round()".as_ptr(),
                    &-(one + ulp),
                    &Xsum::Round(acc),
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
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static MathXsumTest_RoundingEdgeCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_RoundingEdgeCases_Test_test_info_() {
    *MathXsumTest_RoundingEdgeCases_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3567);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RoundingEdgeCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_3567::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MathXsumTest_RoundingEdgeCases_Test>>(TestFactoryImpl::<
                        MathXsumTest_RoundingEdgeCases_Test,
                    >::internal_new_fc3ef(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_RoundingEdgeCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MathXsumTest_RoundingEdgeCases_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, start: f64, add: f64, expected: f64) {
        rt::local!(acc, Xsum);
        Xsum::ctor(acc);
        Xsum::Add_f64(acc, start);
        Xsum::Add_f64(acc, add);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"acc.Round()".as_ptr(),
                &raw const expected,
                &Xsum::Round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_f64(
                        Message::op_shl_i8_array_ref::<8>(
                            Message::op_shl_f64(
                                Message::op_shl_i8_array_ref::<8>(t_1.live(), c"Start: ".as_ptr() as *const [i8; 8]),
                                start,
                            ),
                            c", Add: ".as_ptr() as *const [i8; 8],
                        ),
                        add,
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

// Helpers for Verification
//
// Compare implementation against a version using bignums. Original
// implementation by Kevin Gibbons in fuzz.c from xsum.

/// Sufficiently large shift to treat all doubles as integers in Bignum.
pub const kScaleShift: i32 = 2000;

pub unsafe fn DoubleToBignum(val: f64, b: *mut Bignum) {
    if val == 0.0 {
        Bignum::AssignUInt64(b, 0);
        return;
    }
    let d = Double::new(val);
    let sig = d.Significand();
    let exp = d.Exponent();
    let shift = exp.wrapping_add(kScaleShift);
    let _cmp = CmpGEImpl_i32_i32(shift, 0);
    rt::check!(_cmp, V8_Fatal, c"shift >= 0");
    Bignum::AssignUInt64(b, sig);
    Bignum::ShiftLeft(b, shift);
}

/// Converts a Bignum (representing a value * 2^kScaleShift) to a double,
/// with correct rounding (nearest, ties to even).
pub unsafe fn BignumToDouble(bignum_val: *const Bignum, negative: bool) -> f64 {
    rt::local!(zero, Bignum);
    Bignum::ctor(zero);
    if Bignum::Compare(bignum_val, zero) == 0 {
        return if negative { -0.0 } else { 0.0 };
    }
    rt::local!(buffer, [i8; 2048]);
    let ok = Bignum::ToHexString(bignum_val, buffer as *mut i8, size_of::<[i8; 2048]>() as i32);
    rt::check!(ok, V8_Fatal, c"ok");
    let len: usize = rt::strlen(buffer as *const i8);
    let mut first_nz: usize = 0;
    while first_nz < len && *(buffer as *mut i8).add(first_nz) as u8 == b'0' {
        first_nz = first_nz.wrapping_add(1);
    }
    if first_nz == len {
        return if negative { -0.0 } else { 0.0 };
    }
    let mut first_digit_val: i32 = 0;
    let c = *(buffer as *mut i8).add(first_nz);
    if c >= b'0' as i8 && c <= b'9' as i8 {
        first_digit_val = (c as i32).wrapping_sub(b'0' as i32);
    } else if c >= b'A' as i8 && c <= b'F' as i8 {
        first_digit_val = (c as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
    } else if c >= b'a' as i8 && c <= b'f' as i8 {
        first_digit_val = (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
    }
    let mut msb_in_digit: i32 = 0;
    if first_digit_val >= 8 {
        msb_in_digit = 3;
    } else if first_digit_val >= 4 {
        msb_in_digit = 2;
    } else if first_digit_val >= 2 {
        msb_in_digit = 1;
    }
    let msb_pos = (len as i32).wrapping_sub(1).wrapping_sub(first_nz as i32).wrapping_mul(4).wrapping_add(msb_in_digit);
    let mut exponent = msb_pos.wrapping_sub(kScaleShift);
    let mut f: usize = 0;
    let mut bits_filled: i32 = 0;
    f |= (first_digit_val as usize).wrapping_shl(63i32.wrapping_sub(msb_in_digit) as u32);
    bits_filled = bits_filled.wrapping_add(msb_in_digit.wrapping_add(1));
    let mut cur = first_nz.wrapping_add(1);
    while cur < len && bits_filled < 64 {
        let mut hex_val: i32 = 0;
        let ch = *(buffer as *mut i8).add(cur);
        if ch >= b'0' as i8 && ch <= b'9' as i8 {
            hex_val = (ch as i32).wrapping_sub(b'0' as i32);
        } else if ch >= b'A' as i8 && ch <= b'F' as i8 {
            hex_val = (ch as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else if ch >= b'a' as i8 && ch <= b'f' as i8 {
            hex_val = (ch as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        }
        if bits_filled <= 60 {
            f |= (hex_val as usize).wrapping_shl(60i32.wrapping_sub(bits_filled) as u32);
            bits_filled = bits_filled.wrapping_add(4);
        } else {
            let bits_needed: i32 = 64i32.wrapping_sub(bits_filled);
            let bits_unused: i32 = 4i32.wrapping_sub(bits_needed);
            f |= hex_val.wrapping_shr(bits_unused as u32) as usize;
            bits_filled = 64;
        }
        cur = cur.wrapping_add(1);
    }
    let mut sticky = false;
    while cur < len {
        if *(buffer as *mut i8).add(cur) as u8 != b'0' {
            sticky = true;
            break;
        }
        cur = cur.wrapping_add(1);
    }
    let mut mantissa = f >> 11;
    let round_bit = ((f >> 10) & 1) != 0;
    let sticky_bit = sticky || (f & 0x3FF) != 0;
    if round_bit {
        if sticky_bit || (mantissa & 1) != 0 {
            mantissa = mantissa.wrapping_add(1);
            if mantissa >= 1 << 53 {
                mantissa >>= 1;
                exponent = exponent.wrapping_add(1);
            }
        }
    }
    let biased_exp = exponent.wrapping_add(1023);
    if biased_exp >= 2047 {
        return if negative { -f64::INFINITY } else { f64::INFINITY };
    }
    if biased_exp <= 0 {
        return if negative { -0.0 } else { 0.0 };
    }
    let packed_mantissa = mantissa & 0x000F_FFFF_FFFF_FFFF;
    let mut result_bits = ((biased_exp as usize) << 52) | packed_mantissa;
    if negative {
        result_bits |= 0x8000_0000_0000_0000;
    }
    base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const result_bits)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_BignumVerificationSmoke_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_BignumVerificationSmoke_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test),
    pub delete: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_BignumVerificationSmoke_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_BignumVerificationSmoke_Test_VTABLE: rt::Const<(
    rt::VTable<MathXsumTest_BignumVerificationSmoke_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTest_BignumVerificationSmoke_Test_vtable {
        destroy: MathXsumTest_BignumVerificationSmoke_Test::dtor,
        delete: |p0| unsafe {
            MathXsumTest_BignumVerificationSmoke_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MathXsumTest_BignumVerificationSmoke_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MathXsumTest_BignumVerificationSmoke_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_BignumVerificationSmoke_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let check_ref = MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut t_2 = rt::room!([f64; 2]);
            rt::temp!(t_1, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_2 = [1.0, 2.0];
                        &raw const t_2
                    } as *const f64,
                    __size_: 2,
                },
            );
            MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda::call(&raw const check_ref, t_1.live(), 3.0);
        }
        {
            let mut t_4 = rt::room!([f64; 3]);
            rt::temp!(t_3, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_3.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_4 = [1e100, 1.0, -1e100];
                        &raw const t_4
                    } as *const f64,
                    __size_: 3,
                },
            );
            MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda::call(&raw const check_ref, t_3.live(), 1.0);
        }
        {
            let mut t_6 = rt::room!([f64; 2]);
            rt::temp!(t_5, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_5.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_6 = [1e100, -1e100];
                        &raw const t_6
                    } as *const f64,
                    __size_: 2,
                },
            );
            MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda::call(&raw const check_ref, t_5.live(), 0.0);
        }
        {
            let mut t_8 = rt::room!([f64; 2]);
            rt::temp!(t_7, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_7.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_8 = [1.1, 2.2];
                        &raw const t_8
                    } as *const f64,
                    __size_: 2,
                },
            );
            MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda::call(
                &raw const check_ref,
                t_7.live(),
                1.1 + 2.2,
            );
        }
    }
}

pub static MathXsumTest_BignumVerificationSmoke_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_BignumVerificationSmoke_Test_test_info_() {
    *MathXsumTest_BignumVerificationSmoke_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7264);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BignumVerificationSmoke".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        271,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                    271,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                    271,
                ),
                unique_ptr_7264::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MathXsumTest_BignumVerificationSmoke_Test>>(
                        TestFactoryImpl::<MathXsumTest_BignumVerificationSmoke_Test>::internal_new_2ae96(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MathXsumTest_BignumVerificationSmoke_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MathXsumTest_BignumVerificationSmoke_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, addends: *mut vector_f64, expected: f64) {
        rt::local!(pos, Bignum);
        Bignum::ctor(pos);
        rt::local!(neg, Bignum);
        Bignum::ctor(neg);
        Bignum::AssignUInt64(pos, 0);
        Bignum::AssignUInt64(neg, 0);
        for d in rt::values(vector_f64::begin(addends).__i_, vector_f64::end(addends).__i_) {
            rt::local!(b, Bignum);
            Bignum::ctor(b);
            DoubleToBignum(abs_f64(d), b);
            if d >= 0.0 {
                Bignum::AddBignum(pos, b);
            } else {
                Bignum::AddBignum(neg, b);
            }
        }
        let cmp = Bignum::Compare(pos, neg);
        let res: f64 = if cmp == 0 {
            0.0
        } else if cmp > 0 {
            rt::local!(diff, Bignum);
            Bignum::ctor(diff);
            Bignum::AssignBignum(diff, pos);
            Bignum::SubtractBignum(diff, neg);
            BignumToDouble(diff, false)
        } else {
            rt::local!(diff, Bignum);
            Bignum::ctor(diff);
            Bignum::AssignBignum(diff, neg);
            Bignum::SubtractBignum(diff, pos);
            BignumToDouble(diff, true)
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(&raw mut gtest_ar, c"expected".as_ptr(), c"res".as_ptr(), expected, res);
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
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_FuzzAgainstBignum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTest_FuzzAgainstBignum_Test_vtable {
    pub destroy: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test),
    pub delete: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test),
    pub SetUp: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test),
    pub TearDown: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test),
    pub TestBody: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test),
    pub Setup: unsafe fn(*mut MathXsumTest_FuzzAgainstBignum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MathXsumTest_FuzzAgainstBignum_Test_VTABLE: rt::Const<(
    rt::VTable<MathXsumTest_FuzzAgainstBignum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTest_FuzzAgainstBignum_Test_vtable {
        destroy: MathXsumTest_FuzzAgainstBignum_Test::dtor,
        delete: |p0| unsafe {
            MathXsumTest_FuzzAgainstBignum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MathXsumTest_FuzzAgainstBignum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MathXsumTest_FuzzAgainstBignum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MathXsumTest_FuzzAgainstBignum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *FLAGS_gtest_random_seed.p() as isize);
        rt::local!(pos_sum, Bignum);
        Bignum::ctor(pos_sum);
        rt::local!(neg_sum, Bignum);
        Bignum::ctor(neg_sum);
        for _ in 0..1000i32 {
            rt::local!(sacc, Xsum);
            Xsum::ctor(sacc);
            Bignum::AssignUInt64(pos_sum, 0);
            Bignum::AssignUInt64(neg_sum, 0);
            let count = RandomNumberGenerator::NextInt_i32(rng, 7).wrapping_add(2);
            for _ in 0..count {
                let mut v = base_bit_cast_T_144_2b5b3::<isize, f64>(&RandomNumberGenerator::NextInt64(rng));
                if isnan_f64(v) || isinf_f64(v) {
                    v = 0.0;
                }
                Xsum::Add_f64(sacc, v);
                rt::local!(term, Bignum);
                Bignum::ctor(term);
                DoubleToBignum(abs_f64(v), term);
                if v >= 0.0 {
                    Bignum::AddBignum(pos_sum, term);
                } else {
                    Bignum::AddBignum(neg_sum, term);
                }
            }
            let result_s = Xsum::Round(sacc);
            let cmp = Bignum::Compare(pos_sum, neg_sum);
            let result_ref: f64 = if cmp == 0 {
                0.0
            } else if cmp > 0 {
                rt::local!(diff, Bignum);
                Bignum::ctor(diff);
                Bignum::AssignBignum(diff, pos_sum);
                Bignum::SubtractBignum(diff, neg_sum);
                BignumToDouble(diff, false)
            } else {
                rt::local!(diff, Bignum);
                Bignum::ctor(diff);
                Bignum::AssignBignum(diff, neg_sum);
                Bignum::SubtractBignum(diff, pos_sum);
                BignumToDouble(diff, true)
            };
            if abs_f64(result_s) < 1e-300 && abs_f64(result_ref) < 1e-300 {
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperFloatingPointEQ_f64(
                    &raw mut gtest_ar,
                    c"result_s".as_ptr(),
                    c"result_ref".as_ptr(),
                    result_s,
                    result_ref,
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
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            353,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static MathXsumTest_FuzzAgainstBignum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MathXsumTest_FuzzAgainstBignum_Test_test_info_() {
    *MathXsumTest_FuzzAgainstBignum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b58e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FuzzAgainstBignum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_b58e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MathXsumTest_FuzzAgainstBignum_Test>>(TestFactoryImpl::<
                        MathXsumTest_FuzzAgainstBignum_Test,
                    >::internal_new_4a123(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTest_FuzzAgainstBignum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
