// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/utils-unittest.cc

use crate::imports::strncmp;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrUtilsTestBitSetComputerTest, UniquePtrUtilsTestCPlusPlus11FeaturesTest, UniquePtrUtilsTestCollectorTest,
    UniquePtrUtilsTestIsInBoundsTest, UniquePtrUtilsTestMemMoveTest, UniquePtrUtilsTestPassesFilterTestTest,
    UniquePtrUtilsTestSNPrintFTest, UniquePtrUtilsTestSequenceCollectorRegressionTest,
    UniquePtrUtilsTestSequenceCollectorTest, UniquePtrUtilsTestUtils1Test, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitSetComputer;
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_i32_usize, fatal, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::copies::base::logging::cmp_eq_impl_i8;
use crate::src::numbers::conversions::{fast_d2_i, fast_d2_i_checked};
use crate::src::utils::memcopy::mem_move;
use crate::src::utils::utils::{passes_filter, saturate_add};
use crate::test_::common::collector::{Collector, SequenceCollector};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32_2;
use crate::test_::unittests::copies::src::utils::utils::{
    saturate_add_i16, saturate_add_i32, saturate_add_i64, saturate_add_i8, saturate_add_isize, saturate_add_u32,
    saturate_add_u64, saturate_add_u8, saturate_add_usize, saturate_sub_i16, saturate_sub_i32, saturate_sub_i64,
    saturate_sub_i8, saturate_sub_isize, saturate_sub_u16, saturate_sub_u32, saturate_sub_u64, saturate_sub_u8,
    saturate_sub_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, TypeParameterizedTest, generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16, TypesI64, TypesI8, TypesIsizeI64, TypesU32I64, TypesU64, TypesU8, TypesUsizeI64,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl UtilsTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_I64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_ISIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_I16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_I8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_U32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_U64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_USIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_U16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestVtable<T> {
    pub destroy: unsafe fn(*mut UtilsTest<T>),
    pub delete: unsafe fn(*mut UtilsTest<T>),
    pub set_up: unsafe fn(*mut UtilsTest<T>),
    pub tear_down: unsafe fn(*mut UtilsTest<T>),
    pub test_body: unsafe fn(*mut UtilsTest<T>),
    pub setup: unsafe fn(*mut UtilsTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static UTILS_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<i32> {
        destroy: UtilsTest::<i32>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<i64> {
        destroy: UtilsTest::<i64>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<isize> {
        destroy: UtilsTest::<isize>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<i16> {
        destroy: UtilsTest::<i16>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<i8> {
        destroy: UtilsTest::<i8>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<u8> {
        destroy: UtilsTest::<u8>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<u32> {
        destroy: UtilsTest::<u32>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<u64> {
        destroy: UtilsTest::<u64>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<usize> {
        destroy: UtilsTest::<usize>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable::<u16> {
        destroy: UtilsTest::<u16>::destroy,
        delete: |p0| unsafe {
            UtilsTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateSubTest<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl UtilsTestSaturateSubTest<i32> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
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
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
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
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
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
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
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
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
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
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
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
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &saturate_sub_i32(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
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
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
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
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max / 3, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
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
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max / 5, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq!(
            t,
            &saturate_sub_i32(min / 3, max),
            &raw const min,
            c"SaturateSub<TypeParam>(min / 3, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min / 9, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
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
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max, min / 3),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_2!(
            t,
            &saturate_sub_i32(min, max / 3),
            &raw const min,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i32(max / 3 * 2, min / 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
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
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i32(min / 3 * 2, max / 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &saturate_sub_i32(x, y),
                                                &x.wrapping_sub(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i32>::construct(this as *mut UtilsTest<i32>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i32>::destroy(this as *mut UtilsTest<i32>); }
}

impl UtilsTestSaturateSubTest<i64> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &saturate_sub_i64(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max / 3, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max / 5, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min / 9, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max, min / 3),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i64(max / 3 * 2, min / 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i64(min / 3 * 2, max / 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<i64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<i64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i64, i64>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &saturate_sub_i64(x, y),
                                                &x.wrapping_sub(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i64>::construct(this as *mut UtilsTest<i64>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i64>::destroy(this as *mut UtilsTest<i64>); }
}

impl UtilsTestSaturateSubTest<isize> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min, 0),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max, 0),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min, max / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min.wrapping_add(1), 2),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                saturate_sub_isize(min, min),
                0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(0, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max / 3, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max / 5, min),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min / 3, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min / 9, max),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max, min / 3),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min, max / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                saturate_sub_isize(max / 3 * 2, min / 2),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                saturate_sub_isize(min / 3 * 2, max / 2),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [isize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<isize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<isize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare_isize(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                saturate_sub_isize(x, y),
                                                x.wrapping_sub(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<isize>::construct(this as *mut UtilsTest<isize>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<isize>::destroy(this as *mut UtilsTest<isize>); }
}

impl UtilsTestSaturateSubTest<i16> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16(min, (max as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &saturate_sub_i16(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16((max as i32 / 3) as i16, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16((max as i32 / 5) as i16, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16((min as i32 / 3) as i16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16((min as i32 / 9) as i16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16(max, (min as i32 / 3) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16(min, (max as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i16((max as i32 / 3 * 2) as i16, (min as i32 / 2) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i16((min as i32 / 3 * 2) as i16, (max as i32 / 2) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<i16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<i16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i16, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &saturate_sub_i16(x, y),
                                                &(x as i32 - y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i16>::construct(this as *mut UtilsTest<i16>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i16>::destroy(this as *mut UtilsTest<i16>); }
}

impl UtilsTestSaturateSubTest<i8> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8(min, (max as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"static_cast<TypeParam>(0)".as_ptr(),
                &saturate_sub_i8(min, min),
                &0,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8(0, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8((max as i32 / 3) as i8, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 5, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8((max as i32 / 5) as i8, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8((min as i32 / 3) as i8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 9, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8((min as i32 / 9) as i8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min / 3)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8(max, (min as i32 / 3) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8(min, (max as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_i8((max as i32 / 3 * 2) as i8, (min as i32 / 2) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_i8((min as i32 / 3 * 2) as i8, (max as i32 / 2) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl_i8(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl_i8(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i8, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"x - y".as_ptr(),
                                                &saturate_sub_i8(x, y),
                                                &(x as i32 - y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        89,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i8>::construct(this as *mut UtilsTest<i8>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i8>::destroy(this as *mut UtilsTest<i8>); }
}

impl UtilsTestSaturateSubTest<u8> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u8(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u8(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(min, (max as i32 / 3) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8((max as i32 / 3) as u8, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u8(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl_3::<u8, CharTraitsI8>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl_3::<u8, CharTraitsI8>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u8, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &saturate_sub_u8(x, y),
                                                &if y > x { min as i32 } else { x as i32 - y as i32 },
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u8>::construct(this as *mut UtilsTest<u8>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u8>::destroy(this as *mut UtilsTest<u8>); }
}

impl UtilsTestSaturateSubTest<u32> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u32(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u32(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u32(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<u32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<u32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare_u32(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &saturate_sub_u32(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u32>::construct(this as *mut UtilsTest<u32>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u32>::destroy(this as *mut UtilsTest<u32>); }
}

impl UtilsTestSaturateSubTest<u64> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u64(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u64(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u64(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<u64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<u64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u64, u64>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &saturate_sub_u64(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u64>::construct(this as *mut UtilsTest<u64>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u64>::destroy(this as *mut UtilsTest<u64>); }
}

impl UtilsTestSaturateSubTest<usize> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_usize(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_usize(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(min, max / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(max / 3, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_usize(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [usize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<usize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<usize, usize>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &saturate_sub_usize(x, y),
                                                &if y > x { min } else { x.wrapping_sub(y) },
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<usize>::construct(this as *mut UtilsTest<usize>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<usize>::destroy(this as *mut UtilsTest<usize>); }
}

impl UtilsTestSaturateSubTest<u16> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, 0)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(min, 0),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, 0)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u16(max, 0),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max, min)".as_ptr(),
                c"max".as_ptr(),
                &saturate_sub_u16(max, min),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(min, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, max / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(min, (max as i32 / 3) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min + 1, 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(min.wrapping_add(1), 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(0, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(0, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(0, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max / 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16((max as i32 / 3) as u16, max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateSub<TypeParam>(max - 3, max)".as_ptr(),
                c"min".as_ptr(),
                &saturate_sub_u16(max.wrapping_sub(3), max),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            86,
                            Message::shl::<u16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            87,
                                            Message::shl::<u16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u16, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateSub<TypeParam>(x, y)".as_ptr(),
                                                c"y > x ? min : x - y".as_ptr(),
                                                &saturate_sub_u16(x, y),
                                                &if y > x { min as i32 } else { x as i32 - y as i32 },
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        91,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u16>::construct(this as *mut UtilsTest<u16>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u16>::destroy(this as *mut UtilsTest<u16>); }
}

pub static GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_sub_registered() {
    *GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64>::register_str_2::<
            UtilsTestSaturateSubTest<i8>,
            TypesIsizeI64,
            UtilsTestSaturateSubTest<u8>,
            TypesUsizeI64,
            UtilsTestSaturateSubTest<i16>,
            TypesI64,
            UtilsTestSaturateSubTest<u16>,
            TypesU64,
            UtilsTestSaturateSubTest<i32>,
            TypesI8,
            UtilsTestSaturateSubTest<u32>,
            TypesU8,
            UtilsTestSaturateSubTest<isize>,
            TypesI16,
            UtilsTestSaturateSubTest<usize>,
            UtilsTestSaturateSubTest<i64>,
            UtilsTestSaturateSubTest<u64>,
            UtilsTestSaturateSubTest<i8>,
            UtilsTestSaturateSubTest<u8>,
            UtilsTestSaturateSubTest<i16>,
            UtilsTestSaturateSubTest<u16>,
            UtilsTestSaturateSubTest<i32>,
            UtilsTestSaturateSubTest<u32>,
            UtilsTestSaturateSubTest<isize>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 46);
                t_2.live()
            },
            c"UtilsTest".as_ptr(),
            c"SaturateSub".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64, TypesIsizeI64>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateSubTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i32> {
            destroy: UtilsTestSaturateSubTest::<i32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i64> {
            destroy: UtilsTestSaturateSubTest::<i64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<isize> {
            destroy: UtilsTestSaturateSubTest::<isize>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<isize>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i16> {
            destroy: UtilsTestSaturateSubTest::<i16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i8> {
            destroy: UtilsTestSaturateSubTest::<i8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u8> {
            destroy: UtilsTestSaturateSubTest::<u8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u32> {
            destroy: UtilsTestSaturateSubTest::<u32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u64> {
            destroy: UtilsTestSaturateSubTest::<u64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<usize> {
            destroy: UtilsTestSaturateSubTest::<usize>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<usize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<usize>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u16> {
            destroy: UtilsTestSaturateSubTest::<u16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTest::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTest<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl UtilsTestSaturateAddTest<i32> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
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
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i32(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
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
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i32(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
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
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i32(max / 8 * 7, max / 3 * 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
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
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i32(min / 3 * 2, min / 8 * 7),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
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
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i32(max / 20 * 18, max / 25 * 18),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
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
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i32(min / 3 * 2, min / 3 * 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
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
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i32(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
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
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i32(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i32, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_i32(x, y),
                                                &x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i32>::construct(this as *mut UtilsTest<i32>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i32>::destroy(this as *mut UtilsTest<i32>); }
}

impl UtilsTestSaturateAddTest<i64> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i64(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i64(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i64(max / 8 * 7, max / 3 * 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i64(min / 3 * 2, min / 8 * 7),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i64(max / 20 * 18, max / 25 * 18),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i64(min / 3 * 2, min / 3 * 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i64(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i64, i64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i64(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<i64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<i64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i64, i64>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_i64(x, y),
                                                &x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i64>::construct(this as *mut UtilsTest<i64>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i64>::destroy(this as *mut UtilsTest<i64>); }
}

impl UtilsTestSaturateAddTest<isize> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                saturate_add_isize(min, min),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                saturate_add_isize(max, max),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                saturate_add_isize(min, min / 3),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                saturate_add_isize(max / 8 * 7, max / 3 * 2),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                saturate_add_isize(min / 3 * 2, min / 8 * 7),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                saturate_add_isize(max / 20 * 18, max / 25 * 18),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                saturate_add_isize(min / 3 * 2, min / 3 * 2),
                min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                saturate_add_isize(max.wrapping_sub(1), 2),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                saturate_add_isize(max.wrapping_sub(100), 101),
                max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [isize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<isize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<isize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare_isize(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                saturate_add_isize(x, y),
                                                x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<isize>::construct(this as *mut UtilsTest<isize>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<isize>::destroy(this as *mut UtilsTest<isize>); }
}

impl UtilsTestSaturateAddTest<i16> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i16(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i16(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i16(min, (min as i32 / 3) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i16((max as i32 / 8 * 7) as i16, (max as i32 / 3 * 2) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i16((min as i32 / 3 * 2) as i16, (min as i32 / 8 * 7) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i16((max as i32 / 20 * 18) as i16, (max as i32 / 25 * 18) as i16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i16((min as i32 / 3 * 2) as i16, (min as i32 / 3 * 2) as i16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i16(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i16, i16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i16(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<i16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<i16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i16, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_i16(x, y),
                                                &(x as i32 + y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i16>::construct(this as *mut UtilsTest<i16>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i16>::destroy(this as *mut UtilsTest<i16>); }
}

impl UtilsTestSaturateAddTest<i8> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i8(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i8(min, (min as i32 / 3) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i8((max as i32 / 8 * 7) as i8, (max as i32 / 3 * 2) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i8((min as i32 / 3 * 2) as i8, (min as i32 / 8 * 7) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i8((max as i32 / 20 * 18) as i8, (max as i32 / 25 * 18) as i8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_i8((min as i32 / 3 * 2) as i8, (min as i32 / 3 * 2) as i8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i8(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_i8(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl_i8(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl_i8(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<i8, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_i8(x, y),
                                                &(x as i32 + y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<i8>::construct(this as *mut UtilsTest<i8>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<i8>::destroy(this as *mut UtilsTest<i8>); }
}

impl UtilsTestSaturateAddTest<u8> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u8(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u8(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u8(min, (min as i32 / 3) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u8((max as i32 / 8 * 7) as u8, (max as i32 / 3 * 2) as u8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u8((min as i32 / 3 * 2) as u8, (min as i32 / 8 * 7) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u8((max as i32 / 20 * 18) as u8, (max as i32 / 25 * 18) as u8),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u8((min as i32 / 3 * 2) as u8, (min as i32 / 3 * 2) as u8),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u8(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, u8>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u8(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl_3::<u8, CharTraitsI8>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl_3::<u8, CharTraitsI8>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u8, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_u8(x, y),
                                                &(x as i32 + y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u8>::construct(this as *mut UtilsTest<u8>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u8>::destroy(this as *mut UtilsTest<u8>); }
}

impl UtilsTestSaturateAddTest<u32> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u32(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u32(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u32(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u32(max / 8 * 7, max / 3 * 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u32(min / 3 * 2, min / 8 * 7),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u32(max / 20 * 18, max / 25 * 18),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u32(min / 3 * 2, min / 3 * 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u32(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u32(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<u32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<u32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare_u32(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_u32(x, y),
                                                &x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u32>::construct(this as *mut UtilsTest<u32>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u32>::destroy(this as *mut UtilsTest<u32>); }
}

impl UtilsTestSaturateAddTest<u64> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u64(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u64(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u64(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u64(max / 8 * 7, max / 3 * 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u64(min / 3 * 2, min / 8 * 7),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u64(max / 20 * 18, max / 25 * 18),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_u64(min / 3 * 2, min / 3 * 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u64(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u64, u64>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_u64(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<u64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<u64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u64, u64>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_u64(x, y),
                                                &x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u64>::construct(this as *mut UtilsTest<u64>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u64>::destroy(this as *mut UtilsTest<u64>); }
}

impl UtilsTestSaturateAddTest<usize> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_usize(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_usize(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_usize(min, min / 3),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_usize(max / 8 * 7, max / 3 * 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_usize(min / 3 * 2, min / 8 * 7),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_usize(max / 20 * 18, max / 25 * 18),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add_usize(min / 3 * 2, min / 3 * 2),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_usize(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add_usize(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let test_cases: [usize; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(&raw const test_cases) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<usize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<usize, usize>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add_usize(x, y),
                                                &x.wrapping_add(y),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<usize>::construct(this as *mut UtilsTest<usize>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<usize>::destroy(this as *mut UtilsTest<usize>); }
}

impl UtilsTestSaturateAddTest<u16> {
    pub unsafe fn test_body(this: *mut Self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add(min, min),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max, max)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add(max, max),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min, min / 3)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add(min, (min as i32 / 3) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add((max as i32 / 8 * 7) as u16, (max as i32 / 3 * 2) as u16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add((min as i32 / 3 * 2) as u16, (min as i32 / 8 * 7) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add((max as i32 / 20 * 18) as u16, (max as i32 / 25 * 18) as u16),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".as_ptr(),
                c"min".as_ptr(),
                &saturate_add((min as i32 / 3 * 2) as u16, (min as i32 / 3 * 2) as u16),
                &raw const min,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 1, 2)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add(max.wrapping_sub(1), 2),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u16, u16>(
                &raw mut gtest_ar,
                c"SaturateAdd<TypeParam>(max - 100, 101)".as_ptr(),
                c"max".as_ptr(),
                &saturate_add(max.wrapping_sub(100), 101),
                &raw const max,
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
                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            122,
                            Message::shl::<u16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(&raw const test_cases) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                            123,
                                            Message::shl::<u16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::compare::<u16, i32>(
                                                &raw mut gtest_ar,
                                                c"SaturateAdd<TypeParam>(x, y)".as_ptr(),
                                                c"x + y".as_ptr(),
                                                &saturate_add(x, y),
                                                &(x as i32 + y as i32),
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
                                                        c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                                                        124,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::assign(t_2.live(), a);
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
    pub unsafe fn construct(this: *mut Self) {
        UtilsTest::<u16>::construct(this as *mut UtilsTest<u16>);
        (*this).base.base.vptr = rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTest::<u16>::destroy(this as *mut UtilsTest<u16>); }
}

pub static GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_add_registered() {
    *GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64>::register_str_2::<
            UtilsTestSaturateAddTest<i8>,
            TypesIsizeI64,
            UtilsTestSaturateAddTest<u8>,
            TypesUsizeI64,
            UtilsTestSaturateAddTest<i16>,
            TypesI64,
            UtilsTestSaturateAddTest<u16>,
            TypesU64,
            UtilsTestSaturateAddTest<i32>,
            TypesI8,
            UtilsTestSaturateAddTest<u32>,
            TypesU8,
            UtilsTestSaturateAddTest<isize>,
            TypesI16,
            UtilsTestSaturateAddTest<usize>,
            UtilsTestSaturateAddTest<i64>,
            UtilsTestSaturateAddTest<u64>,
            UtilsTestSaturateAddTest<i8>,
            UtilsTestSaturateAddTest<u8>,
            UtilsTestSaturateAddTest<i16>,
            UtilsTestSaturateAddTest<u16>,
            UtilsTestSaturateAddTest<i32>,
            UtilsTestSaturateAddTest<u32>,
            UtilsTestSaturateAddTest<isize>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 97);
                t_2.live()
            },
            c"UtilsTest".as_ptr(),
            c"SaturateAdd".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64, TypesIsizeI64>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i32> {
            destroy: UtilsTestSaturateAddTest::<i32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i64> {
            destroy: UtilsTestSaturateAddTest::<i64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<isize> {
            destroy: UtilsTestSaturateAddTest::<isize>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<isize>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i16> {
            destroy: UtilsTestSaturateAddTest::<i16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i8> {
            destroy: UtilsTestSaturateAddTest::<i8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u8> {
            destroy: UtilsTestSaturateAddTest::<u8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u32> {
            destroy: UtilsTestSaturateAddTest::<u32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u64> {
            destroy: UtilsTestSaturateAddTest::<u64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<usize> {
            destroy: UtilsTestSaturateAddTest::<usize>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<usize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<usize>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u16> {
            destroy: UtilsTestSaturateAddTest::<u16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTest::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestPassesFilterTestTest {
    pub base: Test,
}

impl UtilsTestPassesFilterTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"abcdefg")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        130,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefg\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"abcdefg*")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        131,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefg*\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"abc*")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        132,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abc*\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"*")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        133,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"*\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-~")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        134,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-~\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-abcdefgh")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        135,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefgh\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abdefg"),
                        string_view::of(c"-")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        136,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abdefg\", \"-\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-abcdefg")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        137,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefg\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-abcdefg*")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abcdefg*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-abc*")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        139,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-abc*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"-*")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"-*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"~")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"~\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        142,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::of(c"abcdefg"),
                        string_view::of(c"abcdefgh")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        143,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"abcdefg\", \"abcdefgh\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        145,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view::of(c"*")
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        146,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"*\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view::of(c"-")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        147,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"-\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view::of(c"-*")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        148,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"-*\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view::of(c"a")
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        149,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter(\"\", \"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Copy the vectors to give ASan a chance to catch off-by-one OOB reads,
        // which are hidden when the string literal is embedded into the binary
        // and hence always null-terminated.
        rt::local!(name, UniqueArray<i8, *const i8>);
        {
            rt::temp!(t, UniqueArray<i8>);
            unique_copy_of::<i8, string_view, string_view>(t.p(), string_view::of(c"abcdefgh"));
            UniqueArray::<i8, *const i8>::construct_2(name, t.live());
        }
        let _name = rt::guard(name);
        rt::local!(filter, UniqueArray<i8, *const i8>);
        {
            rt::temp!(t, UniqueArray<i8>);
            unique_copy_of::<i8, string_view, string_view>(t.p(), string_view::of(c"abcdefgh*"));
            UniqueArray::<i8, *const i8>::construct_2(filter, t.live());
        }
        let _filter = rt::guard(filter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        string_view::with_s(
                            UniqueArray::<i8, *const i8>::begin(name),
                            UniqueArray::<i8, *const i8>::size(name)
                        ),
                        string_view::with_s(
                            UniqueArray::<i8, *const i8>::begin(filter),
                            UniqueArray::<i8, *const i8>::size(filter)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        159,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PassesFilter({name.begin(), name.size()}, {filter.begin(), filter.size()})".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PassesFilterTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                129,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrUtilsTestPassesFilterTestTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UtilsTestPassesFilterTestTest>,
                    UniquePtrUtilsTestPassesFilterTestTest,
                >(
                    TestFactoryImpl::<UtilsTestPassesFilterTestTest>::new_utils_test_passes_filter_test_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestPassesFilterTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_PASSES_FILTER_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestPassesFilterTestTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestPassesFilterTestTest),
    pub delete: unsafe fn(*mut UtilsTestPassesFilterTestTest),
    pub set_up: unsafe fn(*mut UtilsTestPassesFilterTestTest),
    pub tear_down: unsafe fn(*mut UtilsTestPassesFilterTestTest),
    pub test_body: unsafe fn(*mut UtilsTestPassesFilterTestTest),
    pub setup: unsafe fn(*mut UtilsTestPassesFilterTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_PASSES_FILTER_TEST_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestPassesFilterTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestPassesFilterTestTestVtable {
            destroy: UtilsTestPassesFilterTestTest::destroy,
            delete: |p0| unsafe {
                UtilsTestPassesFilterTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestPassesFilterTestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestIsInBoundsTest {
    pub base: Test,
}

impl UtilsTestIsInBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // for column consistency and terseness

        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 0, 1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        166,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 1, 1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        167,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, 0, 1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        168,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 2, 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        170,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 2, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(2, 0, 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 0, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 0, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        173,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 1, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        174,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 2, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        175,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 2, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 0, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        177,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, 0, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        178,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(2, 0, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        179,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 0, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 3, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        181,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 3, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(3, 0, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        182,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(3, 0, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 1, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        184,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, 1, 2)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        185,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 1, 2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, 2, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        187,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 2, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(2, 1, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        188,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, 1, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let max: usize = usize::MAX;
        let half = max / 2;
        // limit cases.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 0, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        194,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 0, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, 1, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        195,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, 1, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, 0, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        196,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, 0, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 0, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        197,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        198,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max - 1, 0, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        199,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 0, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max - 1, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        200,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max - 1, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max - 1, 1, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        201,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 1, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, max - 1, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        202,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, max - 1, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half, half, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        204,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half, half, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half + 1, half, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        205,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half, half + 1, max)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        206,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half, half + 1, max)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 0, 0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        208,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max, 0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 0, 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        210,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max, 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        211,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 0, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        212,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max, 2)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        213,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, 2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 0, max - 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        215,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 0, max - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(0, max, max - 1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        216,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(0, max, max - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // wraparound cases.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max, 1, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        219,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max, 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(1, max, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        220,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(1, max, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(max - 1, 2, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        221,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(max - 1, 2, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(2, max - 1, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        222,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(2, max - 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half + 1, half + 1, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        223,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half + 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half + 1, half + 1, max)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/utils-unittest.cc"),
                        224,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::IsInBounds<size_t>(half + 1, half + 1, max)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UTILS_TEST_IS_IN_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_is_in_bounds_test_test_info() {
    *UTILS_TEST_IS_IN_BOUNDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IsInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                162,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrUtilsTestIsInBoundsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UtilsTestIsInBoundsTest>,
                    UniquePtrUtilsTestIsInBoundsTest,
                >(
                    TestFactoryImpl::<UtilsTestIsInBoundsTest>::new_utils_test_is_in_bounds_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestIsInBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_IS_IN_BOUNDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestIsInBoundsTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestIsInBoundsTest),
    pub delete: unsafe fn(*mut UtilsTestIsInBoundsTest),
    pub set_up: unsafe fn(*mut UtilsTestIsInBoundsTest),
    pub tear_down: unsafe fn(*mut UtilsTestIsInBoundsTest),
    pub test_body: unsafe fn(*mut UtilsTestIsInBoundsTest),
    pub setup: unsafe fn(*mut UtilsTestIsInBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_IS_IN_BOUNDS_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestIsInBoundsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestIsInBoundsTestVtable {
            destroy: UtilsTestIsInBoundsTest::destroy,
            delete: |p0| unsafe {
                UtilsTestIsInBoundsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestIsInBoundsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub const AREA_SIZE: i32 = 512;

pub unsafe fn test_mem_move(area1: *mut u8, area2: *mut u8, src_offset: i32, dest_offset: i32, length: i32) {
    for i in 0..AREA_SIZE {
        *area1.offset(i as isize) = (i & 0xFF) as u8;
        *area2.offset(i as isize) = (i & 0xFF) as u8;
    }
    mem_move(
        area1.offset(dest_offset as isize) as *mut rt::c_void,
        area1.offset(src_offset as isize) as *const rt::c_void,
        length as usize,
    );
    rt::memmove(
        area2.offset(dest_offset as isize) as *mut rt::c_void,
        area2.offset(src_offset as isize) as *const rt::c_void,
        length as usize,
    );
    if rt::memcmp(area1 as *const rt::c_void, area2 as *const rt::c_void, AREA_SIZE as usize) != 0 {
        rt::printf(
            c"MemMove(): src_offset: %d, dest_offset: %d, length: %d\n".as_ptr(),
            rt::va!(src_offset, dest_offset, length),
        );
        for i in 0..AREA_SIZE {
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
        fatal!(c"memmove error");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestUtils1Test {
    pub base: Test,
}

impl UtilsTestUtils1Test {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(-1000000, fast_d2_i(-1000000.0), c"-1000000 == FastD2I(-1000000.0)");
        check_eq!(-1, fast_d2_i(-1.0), c"-1 == FastD2I(-1.0)");
        check_eq!(0, fast_d2_i(0.0), c"0 == FastD2I(0.0)");
        check_eq!(1, fast_d2_i(1.0), c"1 == FastD2I(1.0)");
        check_eq!(1000000, fast_d2_i(1000000.0), c"1000000 == FastD2I(1000000.0)");
        check_eq!(-1000000, fast_d2_i(-1000000.123), c"-1000000 == FastD2I(-1000000.123)");
        check_eq!(-1, fast_d2_i(-1.234), c"-1 == FastD2I(-1.234)");
        check_eq!(0, fast_d2_i(0.345), c"0 == FastD2I(0.345)");
        check_eq!(1, fast_d2_i(1.234), c"1 == FastD2I(1.234)");
        check_eq!(1000000, fast_d2_i(1000000.123), c"1000000 == FastD2I(1000000.123)");
        // Check that >> is implemented as arithmetic shift right.
        // If this is not true, then arithmetic_shift_right() must be changed,
        // There are also documented right shifts in assembler.cc of
        // int8_t and intptr_t signed integers.
        check_eq!(-2, -8 >> 2, c"-2 == -8 >> 2");
        check_eq!(-2, -8 >> 2, c"-2 == static_cast<int8_t>(-8) >> 2");
        check_eq!(-2, (-8isize >> 2) as i32, c"-2 == static_cast<int>(static_cast<intptr_t>(-8) >> 2)");
        check_eq!(-1000000, fast_d2_i_checked(-1000000.0), c"-1000000 == FastD2IChecked(-1000000.0)");
        check_eq!(-1, fast_d2_i_checked(-1.0), c"-1 == FastD2IChecked(-1.0)");
        check_eq!(0, fast_d2_i_checked(0.0), c"0 == FastD2IChecked(0.0)");
        check_eq!(1, fast_d2_i_checked(1.0), c"1 == FastD2IChecked(1.0)");
        check_eq!(1000000, fast_d2_i_checked(1000000.0), c"1000000 == FastD2IChecked(1000000.0)");
        check_eq!(-1000000, fast_d2_i_checked(-1000000.123), c"-1000000 == FastD2IChecked(-1000000.123)");
        check_eq!(-1, fast_d2_i_checked(-1.234), c"-1 == FastD2IChecked(-1.234)");
        check_eq!(0, fast_d2_i_checked(0.345), c"0 == FastD2IChecked(0.345)");
        check_eq!(1, fast_d2_i_checked(1.234), c"1 == FastD2IChecked(1.234)");
        check_eq!(1000000, fast_d2_i_checked(1000000.123), c"1000000 == FastD2IChecked(1000000.123)");
        check_eq!(i32::MAX, fast_d2_i_checked(1.0e100), c"2147483647 == FastD2IChecked(1.0e100)");
        check_eq!(-2147483647 - 1, fast_d2_i_checked(-1.0e100), c"(-2147483647 -1) == FastD2IChecked(-1.0e100)");
        check_eq!(
            -2147483647 - 1,
            fast_d2_i_checked(f64::NAN),
            c"(-2147483647 -1) == FastD2IChecked(std::numeric_limits<double>::quiet_NaN())"
        );
    }
}

pub static UTILS_TEST_UTILS1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_utils1_test_test_info() {
    *UTILS_TEST_UTILS1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Utils1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                256,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrUtilsTestUtils1Test::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<UtilsTestUtils1Test>, UniquePtrUtilsTestUtils1Test>(
                    TestFactoryImpl::<UtilsTestUtils1Test>::new_utils_test_utils1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestUtils1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_UTILS1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestUtils1TestVtable {
    pub destroy: unsafe fn(*mut UtilsTestUtils1Test),
    pub delete: unsafe fn(*mut UtilsTestUtils1Test),
    pub set_up: unsafe fn(*mut UtilsTestUtils1Test),
    pub tear_down: unsafe fn(*mut UtilsTestUtils1Test),
    pub test_body: unsafe fn(*mut UtilsTestUtils1Test),
    pub setup: unsafe fn(*mut UtilsTestUtils1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_UTILS1_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestUtils1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestUtils1TestVtable {
            destroy: UtilsTestUtils1Test::destroy,
            delete: |p0| unsafe {
                UtilsTestUtils1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestUtils1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestBitSetComputerTest {
    pub base: Test,
}

impl UtilsTestBitSetComputerTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            0,
            BitSetComputer::<bool, 1, 31, u32>::word_count::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(0),
            c"0 == BoolComputer::word_count(0)"
        );
        check_eq!(
            1,
            BitSetComputer::<bool, 1, 31, u32>::word_count::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(8),
            c"1 == BoolComputer::word_count(8)"
        );
        check_eq!(
            2,
            BitSetComputer::<bool, 1, 31, u32>::word_count::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(
                50
            ),
            c"2 == BoolComputer::word_count(50)"
        );
        check_eq!(
            0,
            BitSetComputer::<bool, 1, 31, u32>::index::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(0, 8),
            c"0 == BoolComputer::index(0, 8)"
        );
        check_eq!(
            100,
            BitSetComputer::<bool, 1, 31, u32>::index::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(100, 8),
            c"100 == BoolComputer::index(100, 8)"
        );
        check_eq!(
            1,
            BitSetComputer::<bool, 1, 31, u32>::index::<{ BitSetComputer::<bool, 1, 31, u32>::ITEMS_PER_WORD }>(0, 40),
            c"1 == BoolComputer::index(0, 40)"
        );
        let mut data: u32 = 0;
        data = BitSetComputer::<bool, 1, 31, u32>::encode(data, 1, true);
        data = BitSetComputer::<bool, 1, 31, u32>::encode(data, 4, true);
        check!(BitSetComputer::<bool, 1, 31, u32>::decode(data, 1), c"BoolComputer::decode(data, 1)");
        check!(BitSetComputer::<bool, 1, 31, u32>::decode(data, 4), c"BoolComputer::decode(data, 4)");
        check!(!BitSetComputer::<bool, 1, 31, u32>::decode(data, 0), c"!BoolComputer::decode(data, 0)");
        check!(!BitSetComputer::<bool, 1, 31, u32>::decode(data, 2), c"!BoolComputer::decode(data, 2)");
        check!(!BitSetComputer::<bool, 1, 31, u32>::decode(data, 3), c"!BoolComputer::decode(data, 3)");
        // Lets store 2 bits per item with 3000 items and verify the values are
        // correct.
        let words: i32 = 750;
        check_eq!(
            words,
            BitSetComputer::<u8, 2, 8, u8>::word_count::<{ BitSetComputer::<u8, 2, 8, u8>::ITEMS_PER_WORD }>(3000),
            c"words == TwoBits::word_count(3000)"
        );
        let offset: i32 = 10;
        let mut buffer = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut buffer, (offset + words) as usize);
        let _buffer = rt::guard(&raw mut buffer);
        for i in 0..words {
            let index =
                BitSetComputer::<u8, 2, 8, u8>::index::<{ BitSetComputer::<u8, 2, 8, u8>::ITEMS_PER_WORD }>(offset, i);
            let mut data = *<UniqueArray<u8>>::index(&raw const buffer, index as usize);
            data = BitSetComputer::<u8, 2, 8, u8>::encode(data, i, (i % 4) as u8);
            *<UniqueArray<u8>>::index(&raw const buffer, index as usize) = data;
        }
        for i in 0..words {
            let index =
                BitSetComputer::<u8, 2, 8, u8>::index::<{ BitSetComputer::<u8, 2, 8, u8>::ITEMS_PER_WORD }>(offset, i);
            let mut data = *<UniqueArray<u8>>::index(&raw const buffer, index as usize);
            let _cmp = cmp_eq_impl_i32_2(i % 4, BitSetComputer::<u8, 2, 8, u8>::decode(data, i));
            rt::check!(_cmp, v8_fatal, c"i % 4 == TwoBits::decode(data, i)");
        }
    }
}

pub static UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_bit_set_computer_test_test_info() {
    *UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitSetComputer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                293,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            UniquePtrUtilsTestBitSetComputerTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UtilsTestBitSetComputerTest>,
                    UniquePtrUtilsTestBitSetComputerTest,
                >(
                    TestFactoryImpl::<UtilsTestBitSetComputerTest>::new_utils_test_bit_set_computer_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestBitSetComputerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_BIT_SET_COMPUTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestBitSetComputerTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestBitSetComputerTest),
    pub delete: unsafe fn(*mut UtilsTestBitSetComputerTest),
    pub set_up: unsafe fn(*mut UtilsTestBitSetComputerTest),
    pub tear_down: unsafe fn(*mut UtilsTestBitSetComputerTest),
    pub test_body: unsafe fn(*mut UtilsTestBitSetComputerTest),
    pub setup: unsafe fn(*mut UtilsTestBitSetComputerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_BIT_SET_COMPUTER_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestBitSetComputerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestBitSetComputerTestVtable {
            destroy: UtilsTestBitSetComputerTest::destroy,
            delete: |p0| unsafe {
                UtilsTestBitSetComputerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestBitSetComputerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSNPrintFTest {
    pub base: Test,
}

impl UtilsTestSNPrintFTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Make sure that strings that are truncated because of too small
        // buffers are zero-terminated anyway.
        let s: *const i8 = c"the quick lazy .... oh forget it!".as_ptr();
        let length = rt::strlen(s) as i32;
        for i in 1..length.wrapping_mul(2) {
            let mut buffer = rt::room!(UniqueArray<i8>);
            <UniqueArray<i8>>::new_for_overwrite(&raw mut buffer, (i + 1) as usize);
            let _buffer = rt::guard(&raw mut buffer);
            *<UniqueArray<i8>>::index(&raw const buffer, i as usize) = TEST_BODY_MARKER;
            let n = sn_print_f(
                <span<i8>>::from_r(Vector::<i8>::with_data(<UniqueArray<i8>>::begin(&raw const buffer), i as usize)),
                c"%s".as_ptr(),
                rt::va!(s),
            );
            check!(n <= i, c"n <= i");
            check!(n == length || n == -1, c"n == length || n == -1");
            check_eq!(
                0,
                strncmp(<UniqueArray<i8>>::begin(&raw const buffer), s, (i - 1) as usize),
                c"0 == strncmp(buffer.begin(), s, i - 1)"
            );
            let _cmp = cmp_eq_impl_i8(TEST_BODY_MARKER, *<UniqueArray<i8>>::index(&raw const buffer, i as usize));
            rt::check!(_cmp, v8_fatal, c"kMarker == buffer[i]");
            if i <= length {
                let _cmp = cmp_eq_impl_i32_usize(i - 1, rt::strlen(<UniqueArray<i8>>::begin(&raw const buffer)));
                rt::check!(_cmp, v8_fatal, c"i - 1 == strlen(buffer.begin())");
            } else {
                let _cmp = cmp_eq_impl_i32_usize(length, rt::strlen(<UniqueArray<i8>>::begin(&raw const buffer)));
                rt::check!(_cmp, v8_fatal, c"length == strlen(buffer.begin())");
            }
        }
    }
}

pub static UTILS_TEST_SN_PRINT_F_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_sn_print_f_test_test_info() {
    *UTILS_TEST_SN_PRINT_F_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SNPrintF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                335,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrUtilsTestSNPrintFTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<UtilsTestSNPrintFTest>, UniquePtrUtilsTestSNPrintFTest>(
                    TestFactoryImpl::<UtilsTestSNPrintFTest>::new_utils_test_sn_print_f_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_MARKER: i8 = 42;

impl UtilsTestSNPrintFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_SN_PRINT_F_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSNPrintFTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestSNPrintFTest),
    pub delete: unsafe fn(*mut UtilsTestSNPrintFTest),
    pub set_up: unsafe fn(*mut UtilsTestSNPrintFTest),
    pub tear_down: unsafe fn(*mut UtilsTestSNPrintFTest),
    pub test_body: unsafe fn(*mut UtilsTestSNPrintFTest),
    pub setup: unsafe fn(*mut UtilsTestSNPrintFTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_SN_PRINT_F_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestSNPrintFTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSNPrintFTestVtable {
            destroy: UtilsTestSNPrintFTest::destroy,
            delete: |p0| unsafe {
                UtilsTestSNPrintFTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSNPrintFTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestMemMoveTest {
    pub base: Test,
}

impl UtilsTestMemMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let area1 = rt::operator_new_array(AREA_SIZE as usize * size_of::<u8>()) as *mut u8;
        let area2 = rt::operator_new_array(AREA_SIZE as usize * size_of::<u8>()) as *mut u8;
        const { assert!(MAX_OFFSET + MAX_LENGTH < AREA_SIZE) };
        let mut src_offset = MIN_OFFSET;
        while src_offset <= MAX_OFFSET {
            let mut dst_offset = MIN_OFFSET;
            while dst_offset <= MAX_OFFSET {
                let mut length: i32 = 0;
                while length <= MAX_LENGTH {
                    test_mem_move(area1, area2, src_offset, dst_offset, length);
                    length += 1;
                }
                dst_offset += 1;
            }
            src_offset += 1;
        }
        if !area1.is_null() {
            rt::operator_delete_array(area1 as *mut rt::c_void);
        }
        if !area2.is_null() {
            rt::operator_delete_array(area2 as *mut rt::c_void);
        }
    }
}

pub static UTILS_TEST_MEM_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_mem_move_test_test_info() {
    *UTILS_TEST_MEM_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MemMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                358,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrUtilsTestMemMoveTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<UtilsTestMemMoveTest>, UniquePtrUtilsTestMemMoveTest>(
                    TestFactoryImpl::<UtilsTestMemMoveTest>::new_utils_test_mem_move_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const MIN_OFFSET: i32 = 32;

pub const MAX_OFFSET: i32 = 64;

pub const MAX_LENGTH: i32 = 128;

impl UtilsTestMemMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_MEM_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestMemMoveTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestMemMoveTest),
    pub delete: unsafe fn(*mut UtilsTestMemMoveTest),
    pub set_up: unsafe fn(*mut UtilsTestMemMoveTest),
    pub tear_down: unsafe fn(*mut UtilsTestMemMoveTest),
    pub test_body: unsafe fn(*mut UtilsTestMemMoveTest),
    pub setup: unsafe fn(*mut UtilsTestMemMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_MEM_MOVE_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestMemMoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestMemMoveTestVtable {
            destroy: UtilsTestMemMoveTest::destroy,
            delete: |p0| unsafe {
                UtilsTestMemMoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestMemMoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestCollectorTest {
    pub base: Test,
}

impl UtilsTestCollectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(Collector<i32>, collector = Collector::<i32>::new(8));
        let loops: i32 = 5;
        let sequential_size: i32 = 1000;
        let block_size: i32 = 7;
        for _ in 0..loops {
            let block = Collector::<i32>::add_block_i32(&raw mut collector, 7, 0xBADCAFE);
            for i in 0..sequential_size {
                Collector::<i32>::add(&raw mut collector, i);
            }
            for i in 0..block_size - 1 {
                *block.index(i as usize) = i * 7;
            }
        }
        let mut result = rt::room!(UniqueArray<i32>);
        Collector::<i32>::to_vector(&raw mut result, &raw mut collector);
        let _result = rt::guard(&raw mut result);
        let _cmp =
            cmp_eq_impl_i32_usize(loops * (block_size + sequential_size), <UniqueArray<i32>>::size(&raw const result));
        rt::check!(_cmp, v8_fatal, c"kLoops * (kBlockSize + kSequentialSize) == result.size()");
        for i in 0..loops {
            let offset = i * (sequential_size + block_size);
            for j in 0..block_size - 1 {
                check_eq!(
                    j * 7,
                    *<UniqueArray<i32>>::index(&raw const result, (offset + j) as usize),
                    c"j * 7 == result[offset + j]"
                );
            }
            check_eq!(
                0xBADCAFE,
                *<UniqueArray<i32>>::index(&raw const result, (offset + block_size - 1) as usize),
                c"0xBADCAFE == result[offset + kBlockSize - 1]"
            );
            for j in 0..sequential_size {
                check_eq!(
                    j,
                    *<UniqueArray<i32>>::index(&raw const result, (offset + block_size + j) as usize),
                    c"j == result[offset + kBlockSize + j]"
                );
            }
        }
    }
}

pub static UTILS_TEST_COLLECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_collector_test_test_info() {
    *UTILS_TEST_COLLECTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Collector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                378,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrUtilsTestCollectorTest::release(
                &mut rt::scoped(
                    make_unique::<TestFactoryImpl<UtilsTestCollectorTest>, UniquePtrUtilsTestCollectorTest>(
                        TestFactoryImpl::<UtilsTestCollectorTest>::new_utils_test_collector_test(),
                    ),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_COLLECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestCollectorTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestCollectorTest),
    pub delete: unsafe fn(*mut UtilsTestCollectorTest),
    pub set_up: unsafe fn(*mut UtilsTestCollectorTest),
    pub tear_down: unsafe fn(*mut UtilsTestCollectorTest),
    pub test_body: unsafe fn(*mut UtilsTestCollectorTest),
    pub setup: unsafe fn(*mut UtilsTestCollectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_COLLECTOR_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestCollectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestCollectorTestVtable {
            destroy: UtilsTestCollectorTest::destroy,
            delete: |p0| unsafe {
                UtilsTestCollectorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestCollectorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSequenceCollectorTest {
    pub base: Test,
}

impl UtilsTestSequenceCollectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SequenceCollector<i32>, collector = SequenceCollector::<i32>::new(8));
        let loops: i32 = 5000;
        let max_sequence_size: i32 = 13;
        let mut total_length: usize = 0;
        for loop_ in 0..loops {
            let seq_length = loop_ % max_sequence_size;
            SequenceCollector::<i32>::start_sequence(&raw mut collector);
            for j in 0..seq_length {
                Collector::<i32>::add(&raw mut collector.base, j);
            }
            let sequence = SequenceCollector::<i32>::end_sequence(&raw mut collector);
            for j in 0..seq_length {
                check_eq!(j, *sequence.index(j as usize), c"j == sequence[j]");
            }
            total_length = total_length.wrapping_add(seq_length as usize);
        }
        let mut result = rt::room!(UniqueArray<i32>);
        Collector::<i32>::to_vector(&raw mut result, &raw mut collector.base);
        let _result = rt::guard(&raw mut result);
        check_eq_3!(total_length, <UniqueArray<i32>>::size(&raw const result), c"total_length == result.size()");
        let mut offset: i32 = 0;
        for loop_ in 0..loops {
            let seq_length = loop_ % max_sequence_size;
            for j in 0..seq_length {
                check_eq!(j, *<UniqueArray<i32>>::index(&raw const result, offset as usize), c"j == result[offset]");
                offset = offset.wrapping_add(1);
            }
        }
    }
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_sequence_collector_test_test_info() {
    *UTILS_TEST_SEQUENCE_COLLECTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SequenceCollector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                406,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            UniquePtrUtilsTestSequenceCollectorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UtilsTestSequenceCollectorTest>,
                    UniquePtrUtilsTestSequenceCollectorTest,
                >(
                    TestFactoryImpl::<UtilsTestSequenceCollectorTest>::new_utils_test_sequence_collector_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestSequenceCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_SEQUENCE_COLLECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSequenceCollectorTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestSequenceCollectorTest),
    pub delete: unsafe fn(*mut UtilsTestSequenceCollectorTest),
    pub set_up: unsafe fn(*mut UtilsTestSequenceCollectorTest),
    pub tear_down: unsafe fn(*mut UtilsTestSequenceCollectorTest),
    pub test_body: unsafe fn(*mut UtilsTestSequenceCollectorTest),
    pub setup: unsafe fn(*mut UtilsTestSequenceCollectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestSequenceCollectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSequenceCollectorTestVtable {
            destroy: UtilsTestSequenceCollectorTest::destroy,
            delete: |p0| unsafe {
                UtilsTestSequenceCollectorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSequenceCollectorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSequenceCollectorRegressionTest {
    pub base: Test,
}

impl UtilsTestSequenceCollectorRegressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SequenceCollector<i8>, collector = SequenceCollector::<i8>::new(16));
        SequenceCollector::<i8>::start_sequence(&raw mut collector);
        Collector::<i8>::add(&raw mut collector.base, b'0' as i8);
        Collector::<i8>::add_block(
            &raw mut collector.base,
            ConstVector::<i8>::with_data(c"12345678901234567890123456789012".as_ptr(), 32),
        );
        let seq = SequenceCollector::<i8>::end_sequence(&raw mut collector);
        check_eq!(
            0,
            strncmp(c"0123456789012345678901234567890123".as_ptr(), seq.begin(), seq.length() as usize),
            c"0 == strncmp(\"0123456789012345678901234567890123\", seq.begin(), seq.length())"
        );
    }
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_sequence_collector_regression_test_test_info() {
    *UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SequenceCollectorRegression".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/utils-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 435)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/utils-unittest.cc".as_ptr(), 435), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/utils-unittest.cc".as_ptr(), 435), UniquePtrUtilsTestSequenceCollectorRegressionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UtilsTestSequenceCollectorRegressionTest>, UniquePtrUtilsTestSequenceCollectorRegressionTest>(TestFactoryImpl::<UtilsTestSequenceCollectorRegressionTest>::new_utils_test_sequence_collector_regression_test())).0) as *mut TestFactoryBase)
    };
}

impl UtilsTestSequenceCollectorRegressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSequenceCollectorRegressionTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest),
    pub delete: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest),
    pub set_up: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest),
    pub tear_down: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest),
    pub test_body: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest),
    pub setup: unsafe fn(*mut UtilsTestSequenceCollectorRegressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_VTABLE: rt::Const<(
    rt::VTable<UtilsTestSequenceCollectorRegressionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestSequenceCollectorRegressionTestVtable {
        destroy: UtilsTestSequenceCollectorRegressionTest::destroy,
        delete: |p0| unsafe {
            UtilsTestSequenceCollectorRegressionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestSequenceCollectorRegressionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestCPlusPlus11FeaturesTest {
    pub base: Test,
}

impl UtilsTestCPlusPlus11FeaturesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let s = TestBodyS { x: true, t: ST { y: 3.1415, z: [1, 2, 3] } };
        check_eq!(2, s.t.z[1], c"2 == s.t.z[1]");
        rt::scoped!(vector<i32, allocator<i32>>, vec = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::<i32>::of(&[11, 22, 33, 44])));
        vector::<i32, allocator<i32>>::push_back_move(&raw mut vec, 55);
        vector::<i32, allocator<i32>>::push_back_move(&raw mut vec, 66);
        for i in rt::each(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut vec).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut vec).__i,
        ) {
            *i = (*i).wrapping_add(1);
        }
        let mut j: i32 = 12;
        for i in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut vec).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut vec).__i,
        ) {
            check_eq!(j, i, c"j == i");
            j = j.wrapping_add(11);
        }
    }
}

pub static UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_c_plus_plus11_features_test_test_info() {
    *UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CPlusPlus11Features".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                446,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrUtilsTestCPlusPlus11FeaturesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UtilsTestCPlusPlus11FeaturesTest>,
                    UniquePtrUtilsTestCPlusPlus11FeaturesTest,
                >(
                    TestFactoryImpl::<UtilsTestCPlusPlus11FeaturesTest>::new_utils_test_c_plus_plus11_features_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyS {
    pub x: bool,
    pub t: ST,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ST {
    pub y: f64,
    pub z: [i32; 3],
}

impl UtilsTestCPlusPlus11FeaturesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestCPlusPlus11FeaturesTestVtable {
    pub destroy: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest),
    pub delete: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest),
    pub set_up: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest),
    pub tear_down: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest),
    pub test_body: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest),
    pub setup: unsafe fn(*mut UtilsTestCPlusPlus11FeaturesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_VTABLE: rt::Const<(
    rt::VTable<UtilsTestCPlusPlus11FeaturesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestCPlusPlus11FeaturesTestVtable {
        destroy: UtilsTestCPlusPlus11FeaturesTest::destroy,
        delete: |p0| unsafe {
            UtilsTestCPlusPlus11FeaturesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestCPlusPlus11FeaturesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
