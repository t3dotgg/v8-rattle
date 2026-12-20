// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/utils-unittest.cc

use crate::imports::strncmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3863_93863, make_unique_T_712, unique_ptr_101d, unique_ptr_3c77, unique_ptr_6899, unique_ptr_6e77,
    unique_ptr_a039, unique_ptr_bf99, unique_ptr_c129, unique_ptr_d7c3, unique_ptr_ed3c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_i32, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{BitSetComputer_bool_1_31_u32, BitSetComputer_u8_2_8_u8};
use crate::src::base::bounds::IsInBounds_usize;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::copies::base::logging::CmpEQImpl_i8_i8;
use crate::src::numbers::conversions::{FastD2I, FastD2IChecked};
use crate::src::utils::memcopy::MemMove;
use crate::src::utils::utils::{PassesFilter, SaturateAdd_u16};
use crate::test_::common::collector::{Collector, SequenceCollector};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;
use crate::test_::unittests::copies::src::base::unique_array::UniqueCopyOf_string_view;
use crate::test_::unittests::copies::src::utils::utils::{
    SaturateAdd_i16, SaturateAdd_i32, SaturateAdd_i64, SaturateAdd_i8, SaturateAdd_isize, SaturateAdd_u32,
    SaturateAdd_u64, SaturateAdd_u8, SaturateAdd_usize, SaturateSub_i16, SaturateSub_i32, SaturateSub_i64,
    SaturateSub_i8, SaturateSub_isize, SaturateSub_u16, SaturateSub_u32, SaturateSub_u64, SaturateSub_u8,
    SaturateSub_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GenerateNames_4621;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, internal_TypeParameterizedTest_97c4b,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types_i8_u8_i16_u16_d9f0;
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_vtable<T> {
    pub destroy: unsafe fn(*mut UtilsTest<T>),
    pub delete: unsafe fn(*mut UtilsTest<T>),
    pub SetUp: unsafe fn(*mut UtilsTest<T>),
    pub TearDown: unsafe fn(*mut UtilsTest<T>),
    pub TestBody: unsafe fn(*mut UtilsTest<T>),
    pub Setup: unsafe fn(*mut UtilsTest<T>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static UtilsTest_i32_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<i32> {
        destroy: UtilsTest::<i32>::utils_unittest_dtor_8e6b1,
        delete: |p0| unsafe {
            UtilsTest::<i32>::utils_unittest_dtor_8e6b1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<i32> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_814cb(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_8e6b1(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_i64_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<i64> {
        destroy: UtilsTest::<i64>::utils_unittest_dtor_39ff9,
        delete: |p0| unsafe {
            UtilsTest::<i64>::utils_unittest_dtor_39ff9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<i64> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_73620(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_39ff9(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_isize_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<isize> {
        destroy: UtilsTest::<isize>::utils_unittest_dtor_12c06,
        delete: |p0| unsafe {
            UtilsTest::<isize>::utils_unittest_dtor_12c06(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<isize> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_5697b(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_12c06(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_i16_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<i16> {
        destroy: UtilsTest::<i16>::utils_unittest_dtor_9e17c,
        delete: |p0| unsafe {
            UtilsTest::<i16>::utils_unittest_dtor_9e17c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<i16> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_dc7a0(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_9e17c(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_i8_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<i8> {
        destroy: UtilsTest::<i8>::utils_unittest_dtor_9aa5a,
        delete: |p0| unsafe {
            UtilsTest::<i8>::utils_unittest_dtor_9aa5a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<i8> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_d96b8(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_9aa5a(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_u8_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<u8> {
        destroy: UtilsTest::<u8>::utils_unittest_dtor_15db8,
        delete: |p0| unsafe {
            UtilsTest::<u8>::utils_unittest_dtor_15db8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<u8> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_72e51(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_15db8(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_u32_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<u32> {
        destroy: UtilsTest::<u32>::utils_unittest_dtor_7b51f,
        delete: |p0| unsafe {
            UtilsTest::<u32>::utils_unittest_dtor_7b51f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<u32> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_afda9(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_7b51f(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_u64_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<u64> {
        destroy: UtilsTest::<u64>::utils_unittest_dtor_b5672,
        delete: |p0| unsafe {
            UtilsTest::<u64>::utils_unittest_dtor_b5672(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<u64> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_43c33(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_b5672(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_usize_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<usize> {
        destroy: UtilsTest::<usize>::utils_unittest_dtor_9af61,
        delete: |p0| unsafe {
            UtilsTest::<usize>::utils_unittest_dtor_9af61(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<usize> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_ee28c(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_9af61(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static UtilsTest_u16_VTABLE: rt::Const<(rt::VTable<UtilsTest_vtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_vtable::<u16> {
        destroy: UtilsTest::<u16>::utils_unittest_dtor_633ff,
        delete: |p0| unsafe {
            UtilsTest::<u16>::utils_unittest_dtor_633ff(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl UtilsTest<u16> {
    #[inline]
    pub unsafe fn utils_unittest_ctor_e339c(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_633ff(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SaturateSub_Test<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SaturateSub_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut UtilsTest_SaturateSub_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UtilsTest_SaturateSub_Test_i32_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<i32> {
            destroy: UtilsTest_SaturateSub_Test::<i32>::utils_unittest_dtor_388fa,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<i32>::utils_unittest_dtor_388fa(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<i32>::utils_unittest_TestBody_a155e,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<i32> {
    pub unsafe fn utils_unittest_TestBody_a155e(this: *mut Self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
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
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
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
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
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
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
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
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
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
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &SaturateSub_i32(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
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
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(max / 3, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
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
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(max / 5, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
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
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min / 9, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32(max, min / 3),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i32((max / 3).wrapping_mul(2), min / 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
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
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i32((min / 3).wrapping_mul(2), max / 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_49, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_49.p());
                                            t_49.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_50, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_50.p());
                                                            t_50.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &SaturateSub_i32(x, y),
                                                &x.wrapping_sub(y),
                                            );
                                            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_51, Message);
                                                    rt::temp!(t_53, AssertHelper);
                                                    Message::ctor(t_51.p());
                                                    let a_52 = t_51.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_53.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_53.live(), a_52);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_f68b0(this: *mut Self) {
        UtilsTest::<i32>::utils_unittest_ctor_814cb(this as *mut UtilsTest<i32>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_388fa(this: *mut Self) {
        UtilsTest::<i32>::utils_unittest_dtor_8e6b1(this as *mut UtilsTest<i32>);
    }
}

pub static UtilsTest_SaturateSub_Test_i64_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<i64> {
            destroy: UtilsTest_SaturateSub_Test::<i64>::utils_unittest_dtor_f27de,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<i64>::utils_unittest_dtor_f27de(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<i64>::utils_unittest_TestBody_4245a,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<i64> {
    pub unsafe fn utils_unittest_TestBody_4245a(this: *mut Self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &SaturateSub_i64(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(max / 3, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(max / 5, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min / 9, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64(max, min / 3),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i64((max / 3).wrapping_mul(2), min / 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i64((min / 3).wrapping_mul(2), max / 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_49, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_i64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_49.p());
                                            t_49.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_50, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_i64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_50.p());
                                                            t_50.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i64_i64(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &SaturateSub_i64(x, y),
                                                &x.wrapping_sub(y),
                                            );
                                            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_51, Message);
                                                    rt::temp!(t_53, AssertHelper);
                                                    Message::ctor(t_51.p());
                                                    let a_52 = t_51.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_53.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_53.live(), a_52);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_8dc33(this: *mut Self) {
        UtilsTest::<i64>::utils_unittest_ctor_73620(this as *mut UtilsTest<i64>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_f27de(this: *mut Self) {
        UtilsTest::<i64>::utils_unittest_dtor_39ff9(this as *mut UtilsTest<i64>);
    }
}

pub static UtilsTest_SaturateSub_Test_isize_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<isize> {
            destroy: UtilsTest_SaturateSub_Test::<isize>::utils_unittest_dtor_850f7,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<isize>::utils_unittest_dtor_850f7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<isize>::utils_unittest_TestBody_9e9e9,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<isize> {
    pub unsafe fn utils_unittest_TestBody_9e9e9(this: *mut Self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min, 0),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(max, 0),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(max, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min, max / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min.wrapping_add(1), 2),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                SaturateSub_isize(min, min),
                0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(0, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(max / 3, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(max / 5, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min / 3, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min / 9, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize(max, min / 3),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize(min, max / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                SaturateSub_isize((max / 3).wrapping_mul(2), min / 2),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                SaturateSub_isize((min / 3).wrapping_mul(2), max / 2),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let test_cases: [isize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_49, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_isize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_49.p());
                                            t_49.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_50, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_isize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_50.p());
                                                            t_50.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                SaturateSub_isize(x, y),
                                                x.wrapping_sub(y),
                                            );
                                            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_51, Message);
                                                    rt::temp!(t_53, AssertHelper);
                                                    Message::ctor(t_51.p());
                                                    let a_52 = t_51.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_53.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_53.live(), a_52);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_9b7de(this: *mut Self) {
        UtilsTest::<isize>::utils_unittest_ctor_5697b(this as *mut UtilsTest<isize>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_850f7(this: *mut Self) {
        UtilsTest::<isize>::utils_unittest_dtor_12c06(this as *mut UtilsTest<isize>);
    }
}

pub static UtilsTest_SaturateSub_Test_i16_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<i16> {
            destroy: UtilsTest_SaturateSub_Test::<i16>::utils_unittest_dtor_f2cdb,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<i16>::utils_unittest_dtor_f2cdb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<i16>::utils_unittest_TestBody_fd242,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<i16> {
    pub unsafe fn utils_unittest_TestBody_fd242(this: *mut Self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16(min, (max as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &SaturateSub_i16(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16((max as i32 / 3) as i16, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16((max as i32 / 5) as i16, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16((min as i32 / 3) as i16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16((min as i32 / 9) as i16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16(max, (min as i32 / 3) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16(min, (max as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i16((max as i32 / 3).wrapping_mul(2) as i16, (min as i32 / 2) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i16((min as i32 / 3).wrapping_mul(2) as i16, (max as i32 / 2) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let test_cases: [i16; 13] = [
            (min as i32 / 23) as i16,
            (max as i32 / 3) as i16,
            63,
            (min as i32 / 6) as i16,
            (max as i32 / 55) as i16,
            (min as i32 / 2) as i16,
            (max as i32 / 2) as i16,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_49, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_i16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_49.p());
                                            t_49.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_50, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_i16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_50.p());
                                                            t_50.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i16_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &SaturateSub_i16(x, y),
                                                &(x as i32).wrapping_sub(y as i32),
                                            );
                                            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_51, Message);
                                                    rt::temp!(t_53, AssertHelper);
                                                    Message::ctor(t_51.p());
                                                    let a_52 = t_51.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_53.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_53.live(), a_52);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_7ba2c(this: *mut Self) {
        UtilsTest::<i16>::utils_unittest_ctor_dc7a0(this as *mut UtilsTest<i16>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_f2cdb(this: *mut Self) {
        UtilsTest::<i16>::utils_unittest_dtor_9e17c(this as *mut UtilsTest<i16>);
    }
}

pub static UtilsTest_SaturateSub_Test_i8_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<i8> {
            destroy: UtilsTest_SaturateSub_Test::<i8>::utils_unittest_dtor_17722,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<i8>::utils_unittest_dtor_17722(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<i8>::utils_unittest_TestBody_9ac7a,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<i8> {
    pub unsafe fn utils_unittest_TestBody_9ac7a(this: *mut Self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8(min, (max as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &SaturateSub_i8(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8((max as i32 / 3) as i8, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8((max as i32 / 5) as i8, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8((min as i32 / 3) as i8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8((min as i32 / 9) as i8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8(max, (min as i32 / 3) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8(min, (max as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_i8((max as i32 / 3).wrapping_mul(2) as i8, (min as i32 / 2) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_i8((min as i32 / 3).wrapping_mul(2) as i8, (max as i32 / 2) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        let test_cases: [i8; 13] = [
            (min as i32 / 23) as i8,
            (max as i32 / 3) as i8,
            63,
            (min as i32 / 6) as i8,
            (max as i32 / 55) as i8,
            (min as i32 / 2) as i8,
            (max as i32 / 2) as i8,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_49, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_49.p());
                                            t_49.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_50, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_50.p());
                                                            t_50.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i8_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &SaturateSub_i8(x, y),
                                                &(x as i32).wrapping_sub(y as i32),
                                            );
                                            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_51, Message);
                                                    rt::temp!(t_53, AssertHelper);
                                                    Message::ctor(t_51.p());
                                                    let a_52 = t_51.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_53.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_53.live(), a_52);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_2414e(this: *mut Self) {
        UtilsTest::<i8>::utils_unittest_ctor_d96b8(this as *mut UtilsTest<i8>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_17722(this: *mut Self) {
        UtilsTest::<i8>::utils_unittest_dtor_9aa5a(this as *mut UtilsTest<i8>);
    }
}

pub static UtilsTest_SaturateSub_Test_u8_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<u8> {
            destroy: UtilsTest_SaturateSub_Test::<u8>::utils_unittest_dtor_629bb,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<u8>::utils_unittest_dtor_629bb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<u8>::utils_unittest_TestBody_cd25e,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<u8> {
    pub unsafe fn utils_unittest_TestBody_cd25e(this: *mut Self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u8(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u8(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(min, (max as i32 / 3) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8((max as i32 / 3) as u8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u8(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let test_cases: [u8; 13] = [
            (min as i32 / 23) as u8,
            (max as i32 / 3) as u8,
            63,
            (min as i32 / 6) as u8,
            (max as i32 / 55) as u8,
            (min as i32 / 2) as u8,
            (max as i32 / 2) as u8,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_34, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_u8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_34.p());
                                            t_34.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_35, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_u8(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_35.p());
                                                            t_35.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u8_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &SaturateSub_u8(x, y),
                                                &if y > x { min as i32 } else { (x as i32).wrapping_sub(y as i32) },
                                            );
                                            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_36, Message);
                                                    rt::temp!(t_38, AssertHelper);
                                                    Message::ctor(t_36.p());
                                                    let a_37 = t_36.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_38.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_38.live(), a_37);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_07cc3(this: *mut Self) {
        UtilsTest::<u8>::utils_unittest_ctor_72e51(this as *mut UtilsTest<u8>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_629bb(this: *mut Self) {
        UtilsTest::<u8>::utils_unittest_dtor_15db8(this as *mut UtilsTest<u8>);
    }
}

pub static UtilsTest_SaturateSub_Test_u32_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<u32> {
            destroy: UtilsTest_SaturateSub_Test::<u32>::utils_unittest_dtor_1b000,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<u32>::utils_unittest_dtor_1b000(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<u32>::utils_unittest_TestBody_4a857,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<u32> {
    pub unsafe fn utils_unittest_TestBody_4a857(this: *mut Self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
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
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u32(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u32(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u32(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_34, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_u32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_34.p());
                                            t_34.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_35, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_u32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_35.p());
                                                            t_35.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u32_u32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &SaturateSub_u32(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
                                            );
                                            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_36, Message);
                                                    rt::temp!(t_38, AssertHelper);
                                                    Message::ctor(t_36.p());
                                                    let a_37 = t_36.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_38.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_38.live(), a_37);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_c26eb(this: *mut Self) {
        UtilsTest::<u32>::utils_unittest_ctor_afda9(this as *mut UtilsTest<u32>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_1b000(this: *mut Self) {
        UtilsTest::<u32>::utils_unittest_dtor_7b51f(this as *mut UtilsTest<u32>);
    }
}

pub static UtilsTest_SaturateSub_Test_u64_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<u64> {
            destroy: UtilsTest_SaturateSub_Test::<u64>::utils_unittest_dtor_05385,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<u64>::utils_unittest_dtor_05385(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<u64>::utils_unittest_TestBody_a55b3,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<u64> {
    pub unsafe fn utils_unittest_TestBody_a55b3(this: *mut Self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u64(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u64(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u64(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_34, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_u64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_34.p());
                                            t_34.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_35, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_u64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_35.p());
                                                            t_35.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u64_u64(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &SaturateSub_u64(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
                                            );
                                            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_36, Message);
                                                    rt::temp!(t_38, AssertHelper);
                                                    Message::ctor(t_36.p());
                                                    let a_37 = t_36.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_38.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_38.live(), a_37);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_506d8(this: *mut Self) {
        UtilsTest::<u64>::utils_unittest_ctor_43c33(this as *mut UtilsTest<u64>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_05385(this: *mut Self) {
        UtilsTest::<u64>::utils_unittest_dtor_b5672(this as *mut UtilsTest<u64>);
    }
}

pub static UtilsTest_SaturateSub_Test_usize_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<usize> {
            destroy: UtilsTest_SaturateSub_Test::<usize>::utils_unittest_dtor_30d02,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<usize>::utils_unittest_dtor_30d02(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<usize>::utils_unittest_TestBody_c16b9,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<usize> {
    pub unsafe fn utils_unittest_TestBody_c16b9(this: *mut Self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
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
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_usize(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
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
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_usize(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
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
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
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
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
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
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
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
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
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
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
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
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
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
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_usize(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let test_cases: [usize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_34, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_34.p());
                                            t_34.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_35, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_usize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_35.p());
                                                            t_35.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_usize_usize(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &SaturateSub_usize(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
                                            );
                                            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_36, Message);
                                                    rt::temp!(t_38, AssertHelper);
                                                    Message::ctor(t_36.p());
                                                    let a_37 = t_36.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_38.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_38.live(), a_37);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_4e80b(this: *mut Self) {
        UtilsTest::<usize>::utils_unittest_ctor_ee28c(this as *mut UtilsTest<usize>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_30d02(this: *mut Self) {
        UtilsTest::<usize>::utils_unittest_dtor_9af61(this as *mut UtilsTest<usize>);
    }
}

pub static UtilsTest_SaturateSub_Test_u16_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateSub_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateSub_Test_vtable::<u16> {
            destroy: UtilsTest_SaturateSub_Test::<u16>::utils_unittest_dtor_bb75d,
            delete: |p0| unsafe {
                UtilsTest_SaturateSub_Test::<u16>::utils_unittest_dtor_bb75d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateSub_Test::<u16>::utils_unittest_TestBody_58b8e,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateSub_Test<u16> {
    pub unsafe fn utils_unittest_TestBody_58b8e(this: *mut Self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u16(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &SaturateSub_u16(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(min, (max as i32 / 3) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16((max as i32 / 3) as u16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &SaturateSub_u16(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let test_cases: [u16; 13] = [
            (min as i32 / 23) as u16,
            (max as i32 / 3) as u16,
            63,
            (min as i32 / 6) as u16,
            (max as i32 / 55) as u16,
            (min as i32 / 2) as u16,
            (max as i32 / 2) as u16,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_86, ScopedTrace);
                    {
                        rt::temp!(t_34, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_86,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::op_shl_u16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_34.p());
                                            t_34.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_86 = rt::guard(gtest_trace_86);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_87, ScopedTrace);
                                    {
                                        rt::temp!(t_35, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_87,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::op_shl_u16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_35.p());
                                                            t_35.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_87 = rt::guard(gtest_trace_87);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u16_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &SaturateSub_u16(x, y),
                                                &if y > x { min as i32 } else { (x as i32).wrapping_sub(y as i32) },
                                            );
                                            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_36, Message);
                                                    rt::temp!(t_38, AssertHelper);
                                                    Message::ctor(t_36.p());
                                                    let a_37 = t_36.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_38.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_38.live(), a_37);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_8536f(this: *mut Self) {
        UtilsTest::<u16>::utils_unittest_ctor_e339c(this as *mut UtilsTest<u16>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateSub_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_bb75d(this: *mut Self) {
        UtilsTest::<u16>::utils_unittest_dtor_633ff(this as *mut UtilsTest<u16>);
    }
}

pub static gtest_UtilsTest_SaturateSub_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_UtilsTest_SaturateSub_registered_() {
    *gtest_UtilsTest_SaturateSub_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_d9f0>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_d6c4b(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/utils/utils-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 46);
            t_1.live()
        }, c"UtilsTest".as_ptr(), c"SaturateSub".as_ptr(), 0, {
            GenerateNames_4621(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SaturateAdd_Test<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SaturateAdd_Test_vtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>),
    pub SetUp: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>),
    pub TearDown: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>),
    pub TestBody: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>),
    pub Setup: unsafe fn(*mut UtilsTest_SaturateAdd_Test<gtest_TypeParam_>) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UtilsTest_SaturateAdd_Test_i32_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<i32> {
            destroy: UtilsTest_SaturateAdd_Test::<i32>::utils_unittest_dtor_0250d,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<i32>::utils_unittest_dtor_0250d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<i32>::utils_unittest_TestBody_cba05,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<i32> {
    pub unsafe fn utils_unittest_TestBody_cba05(this: *mut Self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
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
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i32(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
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
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i32(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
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
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i32((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i32((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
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
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i32((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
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
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i32((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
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
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i32(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i32(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_i32(x, y),
                                                &x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_321e5(this: *mut Self) {
        UtilsTest::<i32>::utils_unittest_ctor_814cb(this as *mut UtilsTest<i32>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_0250d(this: *mut Self) {
        UtilsTest::<i32>::utils_unittest_dtor_8e6b1(this as *mut UtilsTest<i32>);
    }
}

pub static UtilsTest_SaturateAdd_Test_i64_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<i64> {
            destroy: UtilsTest_SaturateAdd_Test::<i64>::utils_unittest_dtor_f3b18,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<i64>::utils_unittest_dtor_f3b18(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<i64>::utils_unittest_TestBody_87998,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<i64> {
    pub unsafe fn utils_unittest_TestBody_87998(this: *mut Self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i64(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i64(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i64((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i64((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i64((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i64((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i64(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i64_i64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i64(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_i64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_i64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i64_i64(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_i64(x, y),
                                                &x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_7d1f1(this: *mut Self) {
        UtilsTest::<i64>::utils_unittest_ctor_73620(this as *mut UtilsTest<i64>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_i64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_f3b18(this: *mut Self) {
        UtilsTest::<i64>::utils_unittest_dtor_39ff9(this as *mut UtilsTest<i64>);
    }
}

pub static UtilsTest_SaturateAdd_Test_isize_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<isize> {
            destroy: UtilsTest_SaturateAdd_Test::<isize>::utils_unittest_dtor_55248,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<isize>::utils_unittest_dtor_55248(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<isize>::utils_unittest_TestBody_e78ad,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<isize> {
    pub unsafe fn utils_unittest_TestBody_e78ad(this: *mut Self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                SaturateAdd_isize(min, min),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                SaturateAdd_isize(max, max),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                SaturateAdd_isize(min, min / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                SaturateAdd_isize((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                SaturateAdd_isize((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                SaturateAdd_isize((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                SaturateAdd_isize((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                SaturateAdd_isize(max.wrapping_sub(1), 2),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                SaturateAdd_isize(max.wrapping_sub(100), 101),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [isize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_isize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_isize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                SaturateAdd_isize(x, y),
                                                x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_30f75(this: *mut Self) {
        UtilsTest::<isize>::utils_unittest_ctor_5697b(this as *mut UtilsTest<isize>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_55248(this: *mut Self) {
        UtilsTest::<isize>::utils_unittest_dtor_12c06(this as *mut UtilsTest<isize>);
    }
}

pub static UtilsTest_SaturateAdd_Test_i16_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<i16> {
            destroy: UtilsTest_SaturateAdd_Test::<i16>::utils_unittest_dtor_067d7,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<i16>::utils_unittest_dtor_067d7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<i16>::utils_unittest_TestBody_25612,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<i16> {
    pub unsafe fn utils_unittest_TestBody_25612(this: *mut Self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i16(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i16(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i16(min, (min as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i16((max as i32 / 8).wrapping_mul(7) as i16, (max as i32 / 3).wrapping_mul(2) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i16((min as i32 / 3).wrapping_mul(2) as i16, (min as i32 / 8).wrapping_mul(7) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i16((max as i32 / 20).wrapping_mul(18) as i16, (max as i32 / 25).wrapping_mul(18) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i16((min as i32 / 3).wrapping_mul(2) as i16, (min as i32 / 3).wrapping_mul(2) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i16(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i16_i16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i16(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [i16; 13] = [
            (min as i32 / 23) as i16,
            (max as i32 / 3) as i16,
            63,
            (min as i32 / 6) as i16,
            (max as i32 / 55) as i16,
            (min as i32 / 2) as i16,
            (max as i32 / 2) as i16,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_i16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_i16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i16_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_i16(x, y),
                                                &(x as i32).wrapping_add(y as i32),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_da552(this: *mut Self) {
        UtilsTest::<i16>::utils_unittest_ctor_dc7a0(this as *mut UtilsTest<i16>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_i16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_067d7(this: *mut Self) {
        UtilsTest::<i16>::utils_unittest_dtor_9e17c(this as *mut UtilsTest<i16>);
    }
}

pub static UtilsTest_SaturateAdd_Test_i8_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<i8> {
            destroy: UtilsTest_SaturateAdd_Test::<i8>::utils_unittest_dtor_0e046,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<i8>::utils_unittest_dtor_0e046(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<i8>::utils_unittest_TestBody_2642e,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<i8> {
    pub unsafe fn utils_unittest_TestBody_2642e(this: *mut Self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i8(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i8(min, (min as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i8((max as i32 / 8).wrapping_mul(7) as i8, (max as i32 / 3).wrapping_mul(2) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i8((min as i32 / 3).wrapping_mul(2) as i8, (min as i32 / 8).wrapping_mul(7) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i8((max as i32 / 20).wrapping_mul(18) as i8, (max as i32 / 25).wrapping_mul(18) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_i8((min as i32 / 3).wrapping_mul(2) as i8, (min as i32 / 3).wrapping_mul(2) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i8(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_i8(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [i8; 13] = [
            (min as i32 / 23) as i8,
            (max as i32 / 3) as i8,
            63,
            (min as i32 / 6) as i8,
            (max as i32 / 55) as i8,
            (min as i32 / 2) as i8,
            (max as i32 / 2) as i8,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::testing_op_shl_i8_i8_ref_132_79f97(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i8_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_i8(x, y),
                                                &(x as i32).wrapping_add(y as i32),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_df192(this: *mut Self) {
        UtilsTest::<i8>::utils_unittest_ctor_d96b8(this as *mut UtilsTest<i8>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_i8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_0e046(this: *mut Self) {
        UtilsTest::<i8>::utils_unittest_dtor_9aa5a(this as *mut UtilsTest<i8>);
    }
}

pub static UtilsTest_SaturateAdd_Test_u8_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<u8> {
            destroy: UtilsTest_SaturateAdd_Test::<u8>::utils_unittest_dtor_674b1,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<u8>::utils_unittest_dtor_674b1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<u8>::utils_unittest_TestBody_b8f4a,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<u8> {
    pub unsafe fn utils_unittest_TestBody_b8f4a(this: *mut Self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u8(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u8(min, (min as i32 / 3) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u8((max as i32 / 8).wrapping_mul(7) as u8, (max as i32 / 3).wrapping_mul(2) as u8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u8((min as i32 / 3).wrapping_mul(2) as u8, (min as i32 / 8).wrapping_mul(7) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u8((max as i32 / 20).wrapping_mul(18) as u8, (max as i32 / 25).wrapping_mul(18) as u8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u8((min as i32 / 3).wrapping_mul(2) as u8, (min as i32 / 3).wrapping_mul(2) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u8(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_u8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u8(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [u8; 13] = [
            (min as i32 / 23) as u8,
            (max as i32 / 3) as u8,
            63,
            (min as i32 / 6) as u8,
            (max as i32 / 55) as u8,
            (min as i32 / 2) as u8,
            (max as i32 / 2) as u8,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_u8(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_u8(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u8_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_u8(x, y),
                                                &(x as i32).wrapping_add(y as i32),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_93c32(this: *mut Self) {
        UtilsTest::<u8>::utils_unittest_ctor_72e51(this as *mut UtilsTest<u8>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_u8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_674b1(this: *mut Self) {
        UtilsTest::<u8>::utils_unittest_dtor_15db8(this as *mut UtilsTest<u8>);
    }
}

pub static UtilsTest_SaturateAdd_Test_u32_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<u32> {
            destroy: UtilsTest_SaturateAdd_Test::<u32>::utils_unittest_dtor_e6c28,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<u32>::utils_unittest_dtor_e6c28(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<u32>::utils_unittest_TestBody_8145f,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<u32> {
    pub unsafe fn utils_unittest_TestBody_8145f(this: *mut Self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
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
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u32(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u32(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u32((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u32((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u32((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u32((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u32(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u32(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_u32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_u32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u32_u32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_u32(x, y),
                                                &x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_a315f(this: *mut Self) {
        UtilsTest::<u32>::utils_unittest_ctor_afda9(this as *mut UtilsTest<u32>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_e6c28(this: *mut Self) {
        UtilsTest::<u32>::utils_unittest_dtor_7b51f(this as *mut UtilsTest<u32>);
    }
}

pub static UtilsTest_SaturateAdd_Test_u64_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<u64> {
            destroy: UtilsTest_SaturateAdd_Test::<u64>::utils_unittest_dtor_eb353,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<u64>::utils_unittest_dtor_eb353(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<u64>::utils_unittest_TestBody_54166,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<u64> {
    pub unsafe fn utils_unittest_TestBody_54166(this: *mut Self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u64(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u64(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u64((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u64((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u64((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u64((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u64(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u64_u64(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u64(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_u64(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_u64(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u64_u64(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_u64(x, y),
                                                &x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_2b0ef(this: *mut Self) {
        UtilsTest::<u64>::utils_unittest_ctor_43c33(this as *mut UtilsTest<u64>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_u64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_eb353(this: *mut Self) {
        UtilsTest::<u64>::utils_unittest_dtor_b5672(this as *mut UtilsTest<u64>);
    }
}

pub static UtilsTest_SaturateAdd_Test_usize_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<usize> {
            destroy: UtilsTest_SaturateAdd_Test::<usize>::utils_unittest_dtor_6f5df,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<usize>::utils_unittest_dtor_6f5df(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<usize>::utils_unittest_TestBody_79061,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<usize> {
    pub unsafe fn utils_unittest_TestBody_79061(this: *mut Self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_usize(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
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
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_usize(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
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
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_usize(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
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
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_usize((max / 8).wrapping_mul(7), (max / 3).wrapping_mul(2)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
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
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_usize((min / 3).wrapping_mul(2), (min / 8).wrapping_mul(7)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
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
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_usize((max / 20).wrapping_mul(18), (max / 25).wrapping_mul(18)),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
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
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_usize((min / 3).wrapping_mul(2), (min / 3).wrapping_mul(2)),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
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
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_usize(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_usize(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [usize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_usize(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_usize(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_usize_usize(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_usize(x, y),
                                                &x.wrapping_add(y),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_84358(this: *mut Self) {
        UtilsTest::<usize>::utils_unittest_ctor_ee28c(this as *mut UtilsTest<usize>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_6f5df(this: *mut Self) {
        UtilsTest::<usize>::utils_unittest_dtor_9af61(this as *mut UtilsTest<usize>);
    }
}

pub static UtilsTest_SaturateAdd_Test_u16_VTABLE: rt::Const<(rt::VTable<UtilsTest_SaturateAdd_Test_vtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SaturateAdd_Test_vtable::<u16> {
            destroy: UtilsTest_SaturateAdd_Test::<u16>::utils_unittest_dtor_71e43,
            delete: |p0| unsafe {
                UtilsTest_SaturateAdd_Test::<u16>::utils_unittest_dtor_71e43(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SaturateAdd_Test::<u16>::utils_unittest_TestBody_5d640,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

impl UtilsTest_SaturateAdd_Test<u16> {
    pub unsafe fn utils_unittest_TestBody_5d640(this: *mut Self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u16(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u16(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u16(min, (min as i32 / 3) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u16((max as i32 / 8).wrapping_mul(7) as u16, (max as i32 / 3).wrapping_mul(2) as u16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u16((min as i32 / 3).wrapping_mul(2) as u16, (min as i32 / 8).wrapping_mul(7) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u16((max as i32 / 20).wrapping_mul(18) as u16, (max as i32 / 25).wrapping_mul(18) as u16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &SaturateAdd_u16((min as i32 / 3).wrapping_mul(2) as u16, (min as i32 / 3).wrapping_mul(2) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u16(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &SaturateAdd_u16(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let test_cases: [u16; 13] = [
            (min as i32 / 23) as u16,
            (max as i32 / 3) as u16,
            63,
            (min as i32 / 6) as u16,
            (max as i32 / 55) as u16,
            (min as i32 / 2) as u16,
            (max as i32 / 2) as u16,
            0,
            1,
            2,
            3,
            4,
            42,
        ];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace_122, ScopedTrace);
                    {
                        rt::temp!(t_28, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_122,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::op_shl_u16(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        {
                                            Message::ctor(t_28.p());
                                            t_28.live()
                                        },
                                        c"x".as_ptr() as *const [i8; 2],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace_122 = rt::guard(gtest_trace_122);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_123, ScopedTrace);
                                    {
                                        rt::temp!(t_29, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_123,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::op_shl_u16(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<2>(
                                                        {
                                                            Message::ctor(t_29.p());
                                                            t_29.live()
                                                        },
                                                        c"y".as_ptr() as *const [i8; 2],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_123 = rt::guard(gtest_trace_123);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_u16_i32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &SaturateAdd_u16(x, y),
                                                &(x as i32).wrapping_add(y as i32),
                                            );
                                            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                {
                                                    rt::temp!(t_30, Message);
                                                    rt::temp!(t_32, AssertHelper);
                                                    Message::ctor(t_30.p());
                                                    let a_31 = t_30.live() as *const Message;
                                                    AssertHelper::ctor(
                                                        t_32.p(),
                                                        TestPartResult::kNonFatalFailure,
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_32.live(), a_31);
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

    #[inline]
    pub unsafe fn utils_unittest_ctor_0425e(this: *mut Self) {
        UtilsTest::<u16>::utils_unittest_ctor_e339c(this as *mut UtilsTest<u16>);
        (*this).base.base.vptr = &raw const UtilsTest_SaturateAdd_Test_u16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn utils_unittest_dtor_71e43(this: *mut Self) {
        UtilsTest::<u16>::utils_unittest_dtor_633ff(this as *mut UtilsTest<u16>);
    }
}

pub static gtest_UtilsTest_SaturateAdd_registered_: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_UtilsTest_SaturateAdd_registered_() {
    *gtest_UtilsTest_SaturateAdd_registered_.p() = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, CodeLocation);
        rt::temp!(t_3, vector_string);
        internal_TypeParameterizedTest_97c4b::<Types_i8_u8_i16_u16_d9f0>::internal_Register_i8_ptr_CodeLocation_i8_ptr_i8_ptr_i32_vector_st_f16d8(rt::EMPTY.as_ptr(), {
            CodeLocation::ctor_string(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"../../test/unittests/utils/utils-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            }, 97);
            t_1.live()
        }, c"UtilsTest".as_ptr(), c"SaturateAdd".as_ptr(), 0, {
            GenerateNames_4621(t_3.p());
            t_3.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_PassesFilterTest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_PassesFilterTest_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_PassesFilterTest_Test),
    pub delete: unsafe fn(*mut UtilsTest_PassesFilterTest_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_PassesFilterTest_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_PassesFilterTest_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_PassesFilterTest_Test),
    pub Setup: unsafe fn(*mut UtilsTest_PassesFilterTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_PassesFilterTest_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_PassesFilterTest_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_PassesFilterTest_Test_vtable {
            destroy: UtilsTest_PassesFilterTest_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_PassesFilterTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_PassesFilterTest_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_PassesFilterTest_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefg\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg*".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                )),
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefg*\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abc*".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abc*\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"*".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"*\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-~".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-~\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-abcdefgh".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefgh\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abdefg".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abdefg\", \"-\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-abcdefg".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefg\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-abcdefg*".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefg*\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-abc*".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abc*\")".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-*".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"~".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"~\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefg".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"abcdefgh".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefgh\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"*".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"*\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"-\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-*".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, basic_string<i8>);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"-*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"a".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: false,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        149,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        // Copy the vectors to give ASan a chance to catch off-by-one OOB reads,
        // which are hidden when the string literal is embedded into the binary
        // and hence always null-terminated.
        rt::local!(name, UniqueArray<i8, *const i8>);
        {
            rt::temp!(t_77, UniqueArray<i8>);
            UniqueCopyOf_string_view(
                t_77.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"abcdefgh".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            );
            UniqueArray::<i8, *const i8>::base_ctor_T_79_7626b(name, t_77.live());
        }
        let _name = rt::guard(name);
        rt::local!(filter, UniqueArray<i8, *const i8>);
        {
            rt::temp!(t_78, UniqueArray<i8>);
            UniqueCopyOf_string_view(
                t_78.p(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"abcdefgh*".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            );
            UniqueArray::<i8, *const i8>::base_ctor_T_79_7626b(filter, t_78.live());
        }
        let _filter = rt::guard(filter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PassesFilter(
                    basic_string_view::<i8, char_traits_i8>::new_T(
                        UniqueArray::<i8, *const i8>::begin(name),
                        UniqueArray::<i8, *const i8>::size(name),
                    ),
                    basic_string_view::<i8, char_traits_i8>::new_T(
                        UniqueArray::<i8, *const i8>::begin(filter),
                        UniqueArray::<i8, *const i8>::size(filter),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_82.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter({name.begin(), name.size()}, {filter.begin(), filter.size()})".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_PassesFilterTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_PassesFilterTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_PassesFilterTest_Test_test_info_() {
    *UtilsTest_PassesFilterTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed3c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PassesFilterTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_ed3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_PassesFilterTest_Test>>(TestFactoryImpl::<
                    UtilsTest_PassesFilterTest_Test,
                >::internal_new_5ae3e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_PassesFilterTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_IsInBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_IsInBounds_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_IsInBounds_Test),
    pub delete: unsafe fn(*mut UtilsTest_IsInBounds_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_IsInBounds_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_IsInBounds_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_IsInBounds_Test),
    pub Setup: unsafe fn(*mut UtilsTest_IsInBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_IsInBounds_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_IsInBounds_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_IsInBounds_Test_vtable {
            destroy: UtilsTest_IsInBounds_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_IsInBounds_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_IsInBounds_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_IsInBounds_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // for column consistency and terseness

        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 0, 1)),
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 1, 1)),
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, 0, 1)),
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 2, 1)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 2, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(2, 0, 1)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 0, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 0, 2)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 1, 2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 2, 2)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 2, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 0, 2)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, 0, 2)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        178,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(2, 0, 2)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        179,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 0, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 3, 2)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 3, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(3, 0, 2)),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        182,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(3, 0, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 1, 2)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 2)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, 1, 2)),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 1, 2)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, 2, 2)),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 2, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(2, 1, 2)),
                expected_result: false,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 1, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        let max: usize = usize::MAX;
        let half = max / 2;
        // limit cases.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 0, max)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, basic_string<i8>);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, 1, max)),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        195,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, 0, max)),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, basic_string<i8>);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 0, max)),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, basic_string<i8>);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max, max)),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        198,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max.wrapping_sub(1), 0, max)),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, basic_string<i8>);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 0, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max.wrapping_sub(1), max)),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, basic_string<i8>);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max - 1, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max.wrapping_sub(1), 1, max)),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 1, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, max.wrapping_sub(1), max)),
                expected_result: true,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_104, basic_string<i8>);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_104.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, max - 1, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(half, half, max)),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, basic_string<i8>);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half, half, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(half.wrapping_add(1), half, max)),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_112, basic_string<i8>);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_112.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(half, half.wrapping_add(1), max)),
                expected_result: true,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half, half + 1, max)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 0, 0)),
                expected_result: false,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_120, basic_string<i8>);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_120.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max, 0)),
                expected_result: false,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_124, basic_string<i8>);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_124.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 0, 1)),
                expected_result: false,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_128, basic_string<i8>);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_128.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max, 1)),
                expected_result: false,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_132, basic_string<i8>);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_132.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 0, 2)),
                expected_result: false,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_136, basic_string<i8>);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_136.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max, 2)),
                expected_result: false,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_137, Message);
                    rt::temp!(t_140, basic_string<i8>);
                    rt::temp!(t_139, AssertHelper);
                    Message::ctor(t_137.p());
                    let a_138 = t_137.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_140.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 0, max.wrapping_sub(1))),
                expected_result: false,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_144, basic_string<i8>);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_144.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, max - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(0, max, max.wrapping_sub(1))),
                expected_result: false,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_148, basic_string<i8>);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_148.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, max - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_148.live()
                        }),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        // wraparound cases.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max, 1, max)),
                expected_result: false,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_149, Message);
                    rt::temp!(t_152, basic_string<i8>);
                    rt::temp!(t_151, AssertHelper);
                    Message::ctor(t_149.p());
                    let a_150 = t_149.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_151.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        219,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_152.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(1, max, max)),
                expected_result: false,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_153, Message);
                    rt::temp!(t_156, basic_string<i8>);
                    rt::temp!(t_155, AssertHelper);
                    Message::ctor(t_153.p());
                    let a_154 = t_153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_155.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, max, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(max.wrapping_sub(1), 2, max)),
                expected_result: false,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_160, basic_string<i8>);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 2, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(2, max.wrapping_sub(1), max)),
                expected_result: false,
            };
            let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_164, basic_string<i8>);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_164.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, max - 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(
                    half.wrapping_add(1),
                    half.wrapping_add(1),
                    max,
                )),
                expected_result: false,
            };
            let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        223,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_168.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half + 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(IsInBounds_usize(
                    half.wrapping_add(1),
                    half.wrapping_add(1),
                    max,
                )),
                expected_result: false,
            };
            let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_172, basic_string<i8>);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_172.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half + 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_172.live()
                        }),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_IsInBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_IsInBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_IsInBounds_Test_test_info_() {
    *UtilsTest_IsInBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e77);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_6e77::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_IsInBounds_Test>>(TestFactoryImpl::<
                    UtilsTest_IsInBounds_Test,
                >::internal_new_af971(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_IsInBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const kAreaSize: i32 = 512;

pub unsafe fn TestMemMove(area1: *mut u8, area2: *mut u8, src_offset: i32, dest_offset: i32, length: i32) {
    for i in 0..kAreaSize {
        *area1.offset(i as isize) = (i & 0xFF) as u8;
        *area2.offset(i as isize) = (i & 0xFF) as u8;
    }
    MemMove(
        area1.offset(dest_offset as isize) as *mut rt::c_void,
        area1.offset(src_offset as isize) as *const rt::c_void,
        length as usize,
    );
    rt::memmove(
        area2.offset(dest_offset as isize) as *mut rt::c_void,
        area2.offset(src_offset as isize) as *const rt::c_void,
        length as usize,
    );
    if rt::memcmp(area1 as *const rt::c_void, area2 as *const rt::c_void, kAreaSize as usize) != 0 {
        rt::printf(
            c"MemMove(): src_offset: %d, dest_offset: %d, length: %d\n".as_ptr(),
            rt::va!(src_offset, dest_offset, length),
        );
        for i in 0..kAreaSize {
            if *area1.offset(i as isize) == *area2.offset(i as isize) {
                continue;
            }
            rt::printf(
                c"diff at offset %d (%p): is %d, should be %d\n".as_ptr(),
                rt::va!(
                    i,
                    area1.offset(i as isize) as *mut rt::c_void,
                    *area1.offset(i as isize) as i32,
                    *area2.offset(i as isize) as i32
                ),
            );
        }
        rt::fatal!(V8_Fatal, c"memmove error");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_Utils1_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_Utils1_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_Utils1_Test),
    pub delete: unsafe fn(*mut UtilsTest_Utils1_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_Utils1_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_Utils1_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_Utils1_Test),
    pub Setup: unsafe fn(*mut UtilsTest_Utils1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_Utils1_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_Utils1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_Utils1_Test_vtable {
            destroy: UtilsTest_Utils1_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_Utils1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_Utils1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_Utils1_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1000000, FastD2I(-1000000.0));
        rt::check!(_cmp, V8_Fatal, c"-1000000 == FastD2I(-1000000.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, FastD2I(-1.0));
        rt::check!(_cmp, V8_Fatal, c"-1 == FastD2I(-1.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FastD2I(0.0));
        rt::check!(_cmp, V8_Fatal, c"0 == FastD2I(0.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FastD2I(1.0));
        rt::check!(_cmp, V8_Fatal, c"1 == FastD2I(1.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1000000, FastD2I(1000000.0));
        rt::check!(_cmp, V8_Fatal, c"1000000 == FastD2I(1000000.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1000000, FastD2I(-1000000.123));
        rt::check!(_cmp, V8_Fatal, c"-1000000 == FastD2I(-1000000.123)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, FastD2I(-1.234));
        rt::check!(_cmp, V8_Fatal, c"-1 == FastD2I(-1.234)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FastD2I(0.345));
        rt::check!(_cmp, V8_Fatal, c"0 == FastD2I(0.345)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FastD2I(1.234));
        rt::check!(_cmp, V8_Fatal, c"1 == FastD2I(1.234)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1000000, FastD2I(1000000.123));
        rt::check!(_cmp, V8_Fatal, c"1000000 == FastD2I(1000000.123)");
        // Check that >> is implemented as arithmetic shift right.
        // If this is not true, then ArithmeticShiftRight() must be changed,
        // There are also documented right shifts in assembler.cc of
        // int8_t and intptr_t signed integers.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, -8 >> 2);
        rt::check!(_cmp, V8_Fatal, c"-2 == -8 >> 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, -8 >> 2);
        rt::check!(_cmp, V8_Fatal, c"-2 == static_cast<int8_t>(-8) >> 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, (-8isize >> 2) as i32);
        rt::check!(_cmp, V8_Fatal, c"-2 == static_cast<int>(static_cast<intptr_t>(-8) >> 2)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1000000, FastD2IChecked(-1000000.0));
        rt::check!(_cmp, V8_Fatal, c"-1000000 == FastD2IChecked(-1000000.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, FastD2IChecked(-1.0));
        rt::check!(_cmp, V8_Fatal, c"-1 == FastD2IChecked(-1.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FastD2IChecked(0.0));
        rt::check!(_cmp, V8_Fatal, c"0 == FastD2IChecked(0.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FastD2IChecked(1.0));
        rt::check!(_cmp, V8_Fatal, c"1 == FastD2IChecked(1.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1000000, FastD2IChecked(1000000.0));
        rt::check!(_cmp, V8_Fatal, c"1000000 == FastD2IChecked(1000000.0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1000000, FastD2IChecked(-1000000.123));
        rt::check!(_cmp, V8_Fatal, c"-1000000 == FastD2IChecked(-1000000.123)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, FastD2IChecked(-1.234));
        rt::check!(_cmp, V8_Fatal, c"-1 == FastD2IChecked(-1.234)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, FastD2IChecked(0.345));
        rt::check!(_cmp, V8_Fatal, c"0 == FastD2IChecked(0.345)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, FastD2IChecked(1.234));
        rt::check!(_cmp, V8_Fatal, c"1 == FastD2IChecked(1.234)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1000000, FastD2IChecked(1000000.123));
        rt::check!(_cmp, V8_Fatal, c"1000000 == FastD2IChecked(1000000.123)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(i32::MAX, FastD2IChecked(1.0e100));
        rt::check!(_cmp, V8_Fatal, c"2147483647 == FastD2IChecked(1.0e100)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((-2147483647i32).wrapping_sub(1), FastD2IChecked(-1.0e100));
        rt::check!(_cmp, V8_Fatal, c"(-2147483647 -1) == FastD2IChecked(-1.0e100)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((-2147483647i32).wrapping_sub(1), FastD2IChecked(f64::NAN));
        rt::check!(_cmp, V8_Fatal, c"(-2147483647 -1) == FastD2IChecked(std::numeric_limits<double>::quiet_NaN())");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_Utils1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_Utils1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_Utils1_Test_test_info_() {
    *UtilsTest_Utils1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utils1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_d7c3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_Utils1_Test>>(TestFactoryImpl::<
                    UtilsTest_Utils1_Test,
                >::internal_new_22bcb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_Utils1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_BitSetComputer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_BitSetComputer_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_BitSetComputer_Test),
    pub delete: unsafe fn(*mut UtilsTest_BitSetComputer_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_BitSetComputer_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_BitSetComputer_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_BitSetComputer_Test),
    pub Setup: unsafe fn(*mut UtilsTest_BitSetComputer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_BitSetComputer_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_BitSetComputer_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_BitSetComputer_Test_vtable {
            destroy: UtilsTest_BitSetComputer_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_BitSetComputer_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_BitSetComputer_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_BitSetComputer_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            BitSetComputer_bool_1_31_u32::word_count::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(0),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == BoolComputer::word_count(0)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            BitSetComputer_bool_1_31_u32::word_count::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(8),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == BoolComputer::word_count(8)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            BitSetComputer_bool_1_31_u32::word_count::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(50),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == BoolComputer::word_count(50)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            BitSetComputer_bool_1_31_u32::index::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(0, 8),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == BoolComputer::index(0, 8)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            100,
            BitSetComputer_bool_1_31_u32::index::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(100, 8),
        );
        rt::check!(_cmp, V8_Fatal, c"100 == BoolComputer::index(100, 8)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            BitSetComputer_bool_1_31_u32::index::<{ BitSetComputer_bool_1_31_u32::base_kItemsPerWord_77970 }>(0, 40),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == BoolComputer::index(0, 40)");
        let mut data: u32 = 0;
        data = BitSetComputer_bool_1_31_u32::encode_u32_i32_bool(data, 1, true);
        data = BitSetComputer_bool_1_31_u32::encode_u32_i32_bool(data, 4, true);
        rt::check!(
            BitSetComputer_bool_1_31_u32::base_decode_u32_i32_dd6d0(data, 1),
            V8_Fatal,
            c"BoolComputer::decode(data, 1)"
        );
        rt::check!(
            BitSetComputer_bool_1_31_u32::base_decode_u32_i32_dd6d0(data, 4),
            V8_Fatal,
            c"BoolComputer::decode(data, 4)"
        );
        rt::check!(
            !BitSetComputer_bool_1_31_u32::base_decode_u32_i32_dd6d0(data, 0),
            V8_Fatal,
            c"!BoolComputer::decode(data, 0)"
        );
        rt::check!(
            !BitSetComputer_bool_1_31_u32::base_decode_u32_i32_dd6d0(data, 2),
            V8_Fatal,
            c"!BoolComputer::decode(data, 2)"
        );
        rt::check!(
            !BitSetComputer_bool_1_31_u32::base_decode_u32_i32_dd6d0(data, 3),
            V8_Fatal,
            c"!BoolComputer::decode(data, 3)"
        );
        // Lets store 2 bits per item with 3000 items and verify the values are
        // correct.
        let words: i32 = 750;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            words,
            BitSetComputer_u8_2_8_u8::word_count::<{ BitSetComputer_u8_2_8_u8::base_kItemsPerWord_4df94 }>(3000),
        );
        rt::check!(_cmp, V8_Fatal, c"words == TwoBits::word_count(3000)");
        let offset: i32 = 10;
        let mut buffer = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::base_New_usize_ecb4d(&raw mut buffer, offset.wrapping_add(words) as usize);
        let _buffer = rt::guard(&raw mut buffer);
        for i in 0..words {
            let index =
                BitSetComputer_u8_2_8_u8::index::<{ BitSetComputer_u8_2_8_u8::base_kItemsPerWord_4df94 }>(offset, i);
            let mut data = *<UniqueArray<u8>>::base_op_index_usize_const_9276d(&raw const buffer, index as usize);
            data = BitSetComputer_u8_2_8_u8::encode(data, i, (i % 4) as u8);
            *<UniqueArray<u8>>::base_op_index_usize_const_9276d(&raw const buffer, index as usize) = data;
        }
        for i in 0..words {
            let index =
                BitSetComputer_u8_2_8_u8::index::<{ BitSetComputer_u8_2_8_u8::base_kItemsPerWord_4df94 }>(offset, i);
            let mut data = *<UniqueArray<u8>>::base_op_index_usize_const_9276d(&raw const buffer, index as usize);
            let _cmp = CmpEQImpl_i32_u8(i % 4, BitSetComputer_u8_2_8_u8::decode(data, i));
            rt::check!(_cmp, V8_Fatal, c"i % 4 == TwoBits::decode(data, i)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_BitSetComputer_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_BitSetComputer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_BitSetComputer_Test_test_info_() {
    *UtilsTest_BitSetComputer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a039);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitSetComputer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    293,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            unique_ptr_a039::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_BitSetComputer_Test>>(TestFactoryImpl::<
                    UtilsTest_BitSetComputer_Test,
                >::internal_new_b4a29(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_BitSetComputer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SNPrintF_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SNPrintF_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_SNPrintF_Test),
    pub delete: unsafe fn(*mut UtilsTest_SNPrintF_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_SNPrintF_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_SNPrintF_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_SNPrintF_Test),
    pub Setup: unsafe fn(*mut UtilsTest_SNPrintF_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_SNPrintF_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_SNPrintF_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SNPrintF_Test_vtable {
            destroy: UtilsTest_SNPrintF_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_SNPrintF_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SNPrintF_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_SNPrintF_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Make sure that strings that are truncated because of too small
        // buffers are zero-terminated anyway.
        let s: *const i8 = c"the quick lazy .... oh forget it!".as_ptr();
        let length = rt::strlen(s) as i32;
        for i in 1..length.wrapping_mul(2) {
            let mut buffer = rt::room!(UniqueArray<i8>);
            <UniqueArray<i8>>::base_NewForOverwrite_usize_e4919(&raw mut buffer, i.wrapping_add(1) as usize);
            let _buffer = rt::guard(&raw mut buffer);
            *<UniqueArray<i8>>::base_op_index_usize_const_9276d(&raw const buffer, i as usize) =
                UtilsTest_SNPrintF_Test_TestBody_kMarker;
            let n = SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(base_Vector_02473::<i8>::new_T_usize(
                    <UniqueArray<i8>>::begin(&raw const buffer),
                    i as usize,
                )),
                c"%s".as_ptr(),
                rt::va!(s),
            );
            rt::check!(n <= i, V8_Fatal, c"n <= i");
            rt::check!(n == length || n == -1, V8_Fatal, c"n == length || n == -1");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                strncmp(<UniqueArray<i8>>::begin(&raw const buffer), s, i.wrapping_sub(1) as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == strncmp(buffer.begin(), s, i - 1)");
            let _cmp = CmpEQImpl_i8_i8(
                UtilsTest_SNPrintF_Test_TestBody_kMarker,
                *<UniqueArray<i8>>::base_op_index_usize_const_9276d(&raw const buffer, i as usize),
            );
            rt::check!(_cmp, V8_Fatal, c"kMarker == buffer[i]");
            if i <= length {
                let _cmp =
                    CmpEQImpl_i32_usize(i.wrapping_sub(1), rt::strlen(<UniqueArray<i8>>::begin(&raw const buffer)));
                rt::check!(_cmp, V8_Fatal, c"i - 1 == strlen(buffer.begin())");
            } else {
                let _cmp = CmpEQImpl_i32_usize(length, rt::strlen(<UniqueArray<i8>>::begin(&raw const buffer)));
                rt::check!(_cmp, V8_Fatal, c"length == strlen(buffer.begin())");
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_SNPrintF_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_SNPrintF_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_SNPrintF_Test_test_info_() {
    *UtilsTest_SNPrintF_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3863_93863);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SNPrintF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    335,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            __Cr_unique_ptr_3863_93863::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_SNPrintF_Test>>(TestFactoryImpl::<
                    UtilsTest_SNPrintF_Test,
                >::internal_new_7c956(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_SNPrintF_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const UtilsTest_SNPrintF_Test_TestBody_kMarker: i8 = 42;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_MemMove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_MemMove_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_MemMove_Test),
    pub delete: unsafe fn(*mut UtilsTest_MemMove_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_MemMove_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_MemMove_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_MemMove_Test),
    pub Setup: unsafe fn(*mut UtilsTest_MemMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_MemMove_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_MemMove_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_MemMove_Test_vtable {
            destroy: UtilsTest_MemMove_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_MemMove_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_MemMove_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_MemMove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let area1 = rt::operator_new(size_of::<[u8; 512]>()) as *mut u8;
        let area2 = rt::operator_new(size_of::<[u8; 512]>()) as *mut u8;
        const {
            assert!(UtilsTest_MemMove_Test_TestBody_kMaxOffset + UtilsTest_MemMove_Test_TestBody_kMaxLength < kAreaSize)
        };
        let mut src_offset = UtilsTest_MemMove_Test_TestBody_kMinOffset;
        while src_offset <= UtilsTest_MemMove_Test_TestBody_kMaxOffset {
            let mut dst_offset = UtilsTest_MemMove_Test_TestBody_kMinOffset;
            while dst_offset <= UtilsTest_MemMove_Test_TestBody_kMaxOffset {
                let mut length: i32 = 0;
                while length <= UtilsTest_MemMove_Test_TestBody_kMaxLength {
                    TestMemMove(area1, area2, src_offset, dst_offset, length);
                    length = length.wrapping_add(1);
                }
                dst_offset = dst_offset.wrapping_add(1);
            }
            src_offset = src_offset.wrapping_add(1);
        }
        if !area1.is_null() {
            rt::operator_delete(area1 as *mut rt::c_void);
        }
        if !area2.is_null() {
            rt::operator_delete(area2 as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_MemMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_MemMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_MemMove_Test_test_info_() {
    *UtilsTest_MemMove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c129);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            unique_ptr_c129::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_MemMove_Test>>(TestFactoryImpl::<
                    UtilsTest_MemMove_Test,
                >::internal_new_30351(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_MemMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const UtilsTest_MemMove_Test_TestBody_kMinOffset: i32 = 32;

pub const UtilsTest_MemMove_Test_TestBody_kMaxOffset: i32 = 64;

pub const UtilsTest_MemMove_Test_TestBody_kMaxLength: i32 = 128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_Collector_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_Collector_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_Collector_Test),
    pub delete: unsafe fn(*mut UtilsTest_Collector_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_Collector_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_Collector_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_Collector_Test),
    pub Setup: unsafe fn(*mut UtilsTest_Collector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_Collector_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_Collector_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_Collector_Test_vtable {
            destroy: UtilsTest_Collector_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_Collector_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_Collector_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_Collector_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut collector = Collector::<i32>::internal_new_i32_374e8(8);
        let _collector = rt::guard(&raw mut collector);
        let kLoops: i32 = 5;
        let kSequentialSize: i32 = 1000;
        let kBlockSize: i32 = 7;
        for _ in 0..kLoops {
            let block = Collector::<i32>::AddBlock_i32(&raw mut collector, 7, 0xBADCAFE);
            for i in 0..kSequentialSize {
                Collector::<i32>::Add(&raw mut collector, i);
            }
            for i in 0..kBlockSize.wrapping_sub(1) {
                *block.op_index(i as usize) = i.wrapping_mul(7);
            }
        }
        let mut result = rt::room!(UniqueArray<i32>);
        Collector::<i32>::ToVector(&raw mut result, &raw mut collector);
        let _result = rt::guard(&raw mut result);
        let _cmp = CmpEQImpl_i32_usize(
            kLoops.wrapping_mul(kBlockSize.wrapping_add(kSequentialSize)),
            <UniqueArray<i32>>::size(&raw const result),
        );
        rt::check!(_cmp, V8_Fatal, c"kLoops * (kBlockSize + kSequentialSize) == result.size()");
        for i in 0..kLoops {
            let offset = i.wrapping_mul(kSequentialSize.wrapping_add(kBlockSize));
            for j in 0..kBlockSize.wrapping_sub(1) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    j.wrapping_mul(7),
                    *<UniqueArray<i32>>::base_op_index_usize_const_9276d(
                        &raw const result,
                        offset.wrapping_add(j) as usize,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j * 7 == result[offset + j]");
            }
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0xBADCAFE,
                *<UniqueArray<i32>>::base_op_index_usize_const_9276d(
                    &raw const result,
                    offset.wrapping_add(kBlockSize).wrapping_sub(1) as usize,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0xBADCAFE == result[offset + kBlockSize - 1]");
            for j in 0..kSequentialSize {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    j,
                    *<UniqueArray<i32>>::base_op_index_usize_const_9276d(
                        &raw const result,
                        offset.wrapping_add(kBlockSize).wrapping_add(j) as usize,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"j == result[offset + kBlockSize + j]");
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_Collector_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_Collector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_Collector_Test_test_info_() {
    *UtilsTest_Collector_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf99);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_bf99::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_Collector_Test>>(TestFactoryImpl::<
                    UtilsTest_Collector_Test,
                >::internal_new_69ebf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_Collector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SequenceCollector_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SequenceCollector_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_SequenceCollector_Test),
    pub delete: unsafe fn(*mut UtilsTest_SequenceCollector_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_SequenceCollector_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_SequenceCollector_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_SequenceCollector_Test),
    pub Setup: unsafe fn(*mut UtilsTest_SequenceCollector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_SequenceCollector_Test_VTABLE: rt::Const<(rt::VTable<UtilsTest_SequenceCollector_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTest_SequenceCollector_Test_vtable {
            destroy: UtilsTest_SequenceCollector_Test::dtor,
            delete: |p0| unsafe {
                UtilsTest_SequenceCollector_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UtilsTest_SequenceCollector_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UtilsTest_SequenceCollector_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut collector = SequenceCollector::<i32>::internal_new_i32_6eeca(8);
        let _collector = rt::guard(&raw mut collector);
        let kLoops: i32 = 5000;
        let kMaxSequenceSize: i32 = 13;
        let mut total_length: usize = 0;
        for loop_ in 0..kLoops {
            let seq_length = loop_ % kMaxSequenceSize;
            SequenceCollector::<i32>::StartSequence(&raw mut collector);
            for j in 0..seq_length {
                Collector::<i32>::Add(&raw mut collector.base, j);
            }
            let sequence = SequenceCollector::<i32>::EndSequence(&raw mut collector);
            for j in 0..seq_length {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(j, *sequence.op_index(j as usize));
                rt::check!(_cmp, V8_Fatal, c"j == sequence[j]");
            }
            total_length = total_length.wrapping_add(seq_length as usize);
        }
        let mut result = rt::room!(UniqueArray<i32>);
        Collector::<i32>::ToVector(&raw mut result, &raw mut collector.base);
        let _result = rt::guard(&raw mut result);
        let _cmp = CmpEQImpl_usize_usize(total_length, <UniqueArray<i32>>::size(&raw const result));
        rt::check!(_cmp, V8_Fatal, c"total_length == result.size()");
        let mut offset: i32 = 0;
        for loop_ in 0..kLoops {
            let seq_length = loop_ % kMaxSequenceSize;
            for j in 0..seq_length {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    j,
                    *<UniqueArray<i32>>::base_op_index_usize_const_9276d(&raw const result, offset as usize),
                );
                rt::check!(_cmp, V8_Fatal, c"j == result[offset]");
                offset = offset.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_SequenceCollector_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_SequenceCollector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_SequenceCollector_Test_test_info_() {
    *UtilsTest_SequenceCollector_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6899);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SequenceCollector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    406,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            unique_ptr_6899::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_SequenceCollector_Test>>(TestFactoryImpl::<
                    UtilsTest_SequenceCollector_Test,
                >::internal_new_56371(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_SequenceCollector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SequenceCollectorRegression_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_SequenceCollectorRegression_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test),
    pub delete: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test),
    pub Setup: unsafe fn(*mut UtilsTest_SequenceCollectorRegression_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_SequenceCollectorRegression_Test_VTABLE: rt::Const<(
    rt::VTable<UtilsTest_SequenceCollectorRegression_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_SequenceCollectorRegression_Test_vtable {
        destroy: UtilsTest_SequenceCollectorRegression_Test::dtor,
        delete: |p0| unsafe {
            UtilsTest_SequenceCollectorRegression_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UtilsTest_SequenceCollectorRegression_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UtilsTest_SequenceCollectorRegression_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut collector = SequenceCollector::<i8>::internal_new_i32_e0720(16);
        let _collector = rt::guard(&raw mut collector);
        SequenceCollector::<i8>::StartSequence(&raw mut collector);
        Collector::<i8>::Add(&raw mut collector.base, b'0' as i8);
        Collector::<i8>::AddBlock(
            &raw mut collector.base,
            base_Vector_d161b::<i8>::new_T_usize(c"12345678901234567890123456789012".as_ptr(), 32),
        );
        let seq = SequenceCollector::<i8>::EndSequence(&raw mut collector);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strncmp(c"0123456789012345678901234567890123".as_ptr(), seq.begin(), seq.length() as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strncmp(\"0123456789012345678901234567890123\", seq.begin(), seq.length())");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_SequenceCollectorRegression_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_SequenceCollectorRegression_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_SequenceCollectorRegression_Test_test_info_() {
    *UtilsTest_SequenceCollectorRegression_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_101d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SequenceCollectorRegression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    435,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                435,
            ),
            unique_ptr_101d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_SequenceCollectorRegression_Test>>(
                    TestFactoryImpl::<UtilsTest_SequenceCollectorRegression_Test>::internal_new_db39a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_SequenceCollectorRegression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_CPlusPlus11Features_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_CPlusPlus11Features_Test_vtable {
    pub destroy: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test),
    pub delete: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test),
    pub SetUp: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test),
    pub TearDown: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test),
    pub TestBody: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test),
    pub Setup: unsafe fn(*mut UtilsTest_CPlusPlus11Features_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UtilsTest_CPlusPlus11Features_Test_VTABLE: rt::Const<(
    rt::VTable<UtilsTest_CPlusPlus11Features_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTest_CPlusPlus11Features_Test_vtable {
        destroy: UtilsTest_CPlusPlus11Features_Test::dtor,
        delete: |p0| unsafe {
            UtilsTest_CPlusPlus11Features_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UtilsTest_CPlusPlus11Features_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UtilsTest_CPlusPlus11Features_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let s = UtilsTest_CPlusPlus11Features_Test_TestBody_S {
            x: true,
            t: UtilsTest_CPlusPlus11Features_Test_TestBody_S_T { y: 3.1415, z: [1, 2, 3] },
        };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, s.t.z[1]);
        rt::check!(_cmp, V8_Fatal, c"2 == s.t.z[1]");
        rt::local!(vec, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            vec,
            initializer_list::<i32> { __begin_: &[11i32, 22, 33, 44] as *const [i32; 4] as *const i32, __size_: 4 },
        );
        let _vec = rt::guard(vec);
        vector_i32::__Cr_push_back_T_780bf(vec, 55);
        vector_i32::__Cr_push_back_T_780bf(vec, 66);
        for i in rt::each(vector_i32::begin(vec).__i_, vector_i32::end(vec).__i_) {
            *i = (*i).wrapping_add(1);
        }
        let mut j: i32 = 12;
        for i in rt::values(vector_i32::begin(vec).__i_, vector_i32::end(vec).__i_) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(j, i);
            rt::check!(_cmp, V8_Fatal, c"j == i");
            j = j.wrapping_add(11);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const UtilsTest_CPlusPlus11Features_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UtilsTest_CPlusPlus11Features_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UtilsTest_CPlusPlus11Features_Test_test_info_() {
    *UtilsTest_CPlusPlus11Features_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c77);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CPlusPlus11Features".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            unique_ptr_3c77::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UtilsTest_CPlusPlus11Features_Test>>(TestFactoryImpl::<
                    UtilsTest_CPlusPlus11Features_Test,
                >::internal_new_91de6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTest_CPlusPlus11Features_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_CPlusPlus11Features_Test_TestBody_S {
    pub x: bool,
    pub t: UtilsTest_CPlusPlus11Features_Test_TestBody_S_T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest_CPlusPlus11Features_Test_TestBody_S_T {
    pub y: f64,
    pub z: [i32; 3],
}
