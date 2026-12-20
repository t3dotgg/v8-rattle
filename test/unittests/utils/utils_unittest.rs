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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorI32Allocator, VectorStringAllocator};
use crate::src::base::bit_field::{BitSetComputerBool, BitSetComputerU8};
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_i32_usize, fatal, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::copies::base::logging::cmp_eq_impl_i8;
use crate::src::numbers::conversions::{fast_d2_i, fast_d2_i_checked};
use crate::src::utils::memcopy::mem_move;
use crate::src::utils::utils::{passes_filter, saturate_add};
use crate::test_::common::collector::{Collector, SequenceCollectorVtable};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTest, generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16I64, TypesI32I64, TypesI64, TypesIsizeI64, TypesU16I64, TypesU32I64, TypesU8I64, TypesUsizeI64,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestVtable<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl UtilsTestVtable<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl UtilsTestVtable<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestVtable_2<T> {
    pub destroy: unsafe fn(*mut UtilsTestVtable<T>),
    pub delete: unsafe fn(*mut UtilsTestVtable<T>),
    pub set_up: unsafe fn(*mut UtilsTestVtable<T>),
    pub tear_down: unsafe fn(*mut UtilsTestVtable<T>),
    pub test_body: unsafe fn(*mut UtilsTestVtable<T>),
    pub setup: unsafe fn(*mut UtilsTestVtable<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static UTILS_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<i32> {
        destroy: UtilsTestVtable::<i32>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<i64> {
        destroy: UtilsTestVtable::<i64>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<isize> {
        destroy: UtilsTestVtable::<isize>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<i16> {
        destroy: UtilsTestVtable::<i16>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<i8> {
        destroy: UtilsTestVtable::<i8>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<u8> {
        destroy: UtilsTestVtable::<u8>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<u32> {
        destroy: UtilsTestVtable::<u32>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<u64> {
        destroy: UtilsTestVtable::<u64>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<usize> {
        destroy: UtilsTestVtable::<usize>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable_2<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestVtable_2::<u16> {
        destroy: UtilsTestVtable::<u16>::destroy,
        delete: |p0| unsafe {
            UtilsTestVtable::<u16>::destroy(p0);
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
pub struct UtilsTestSaturateSubTestVtable<gtest_TypeParam_> {
    pub base: UtilsTestVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl UtilsTestSaturateSubTestVtable<i32> {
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
        UtilsTestVtable::<i32>::construct(this as *mut UtilsTestVtable<i32>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i32>::destroy(this as *mut UtilsTestVtable<i32>); }
}

impl UtilsTestSaturateSubTestVtable<i64> {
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
        UtilsTestVtable::<i64>::construct(this as *mut UtilsTestVtable<i64>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i64>::destroy(this as *mut UtilsTestVtable<i64>); }
}

impl UtilsTestSaturateSubTestVtable<isize> {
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
        UtilsTestVtable::<isize>::construct(this as *mut UtilsTestVtable<isize>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<isize>::destroy(this as *mut UtilsTestVtable<isize>); }
}

impl UtilsTestSaturateSubTestVtable<i16> {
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
        UtilsTestVtable::<i16>::construct(this as *mut UtilsTestVtable<i16>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i16>::destroy(this as *mut UtilsTestVtable<i16>); }
}

impl UtilsTestSaturateSubTestVtable<i8> {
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
        UtilsTestVtable::<i8>::construct(this as *mut UtilsTestVtable<i8>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i8>::destroy(this as *mut UtilsTestVtable<i8>); }
}

impl UtilsTestSaturateSubTestVtable<u8> {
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
                            Message::shl_2::<u8, CharTraitsI8>(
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
                                            Message::shl_2::<u8, CharTraitsI8>(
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
        UtilsTestVtable::<u8>::construct(this as *mut UtilsTestVtable<u8>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u8>::destroy(this as *mut UtilsTestVtable<u8>); }
}

impl UtilsTestSaturateSubTestVtable<u32> {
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
        UtilsTestVtable::<u32>::construct(this as *mut UtilsTestVtable<u32>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u32>::destroy(this as *mut UtilsTestVtable<u32>); }
}

impl UtilsTestSaturateSubTestVtable<u64> {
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
        UtilsTestVtable::<u64>::construct(this as *mut UtilsTestVtable<u64>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u64>::destroy(this as *mut UtilsTestVtable<u64>); }
}

impl UtilsTestSaturateSubTestVtable<usize> {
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
        UtilsTestVtable::<usize>::construct(this as *mut UtilsTestVtable<usize>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<usize>::destroy(this as *mut UtilsTestVtable<usize>); }
}

impl UtilsTestSaturateSubTestVtable<u16> {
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
        UtilsTestVtable::<u16>::construct(this as *mut UtilsTestVtable<u16>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u16>::destroy(this as *mut UtilsTestVtable<u16>); }
}

pub static GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_sub_registered() {
    *GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64>::register_str_12::<
            UtilsTestSaturateSubTestVtable<i8>,
            TypesI16I64,
            UtilsTestSaturateSubTestVtable<u8>,
            TypesU16I64,
            UtilsTestSaturateSubTestVtable<i16>,
            TypesI32I64,
            UtilsTestSaturateSubTestVtable<u16>,
            TypesU32I64,
            UtilsTestSaturateSubTestVtable<i32>,
            TypesIsizeI64,
            UtilsTestSaturateSubTestVtable<u32>,
            TypesUsizeI64,
            UtilsTestSaturateSubTestVtable<isize>,
            TypesI64,
            UtilsTestSaturateSubTestVtable<usize>,
            UtilsTestSaturateSubTestVtable<i64>,
            UtilsTestSaturateSubTestVtable<u64>,
            UtilsTestSaturateSubTestVtable<i8>,
            UtilsTestSaturateSubTestVtable<u8>,
            UtilsTestSaturateSubTestVtable<i16>,
            UtilsTestSaturateSubTestVtable<u16>,
            UtilsTestSaturateSubTestVtable<i32>,
            UtilsTestSaturateSubTestVtable<u32>,
            UtilsTestSaturateSubTestVtable<isize>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    46,
                );
                t_2.live()
            },
            c"UtilsTest".as_ptr(),
            c"SaturateSub".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64, TypesI16I64>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateSubTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateSubTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<i32> {
            destroy: UtilsTestSaturateSubTestVtable::<i32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<i64> {
            destroy: UtilsTestSaturateSubTestVtable::<i64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE: rt::Const<
    (rt::VTable<UtilsTestSaturateSubTestVtable_2<isize>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestSaturateSubTestVtable_2::<isize> {
        destroy: UtilsTestSaturateSubTestVtable::<isize>::destroy,
        delete: |p0| unsafe {
            UtilsTestSaturateSubTestVtable::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestSaturateSubTestVtable::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<i16> {
            destroy: UtilsTestSaturateSubTestVtable::<i16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<i8> {
            destroy: UtilsTestSaturateSubTestVtable::<i8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<u8> {
            destroy: UtilsTestSaturateSubTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<u32> {
            destroy: UtilsTestSaturateSubTestVtable::<u32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<u64> {
            destroy: UtilsTestSaturateSubTestVtable::<u64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE: rt::Const<
    (rt::VTable<UtilsTestSaturateSubTestVtable_2<usize>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestSaturateSubTestVtable_2::<usize> {
        destroy: UtilsTestSaturateSubTestVtable::<usize>::destroy,
        delete: |p0| unsafe {
            UtilsTestSaturateSubTestVtable::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestSaturateSubTestVtable::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateSubTestVtable_2::<u16> {
            destroy: UtilsTestSaturateSubTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateSubTestVtable::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateSubTestVtable::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTestVtable<gtest_TypeParam_> {
    pub base: UtilsTestVtable<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl UtilsTestSaturateAddTestVtable<i32> {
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
        UtilsTestVtable::<i32>::construct(this as *mut UtilsTestVtable<i32>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i32>::destroy(this as *mut UtilsTestVtable<i32>); }
}

impl UtilsTestSaturateAddTestVtable<i64> {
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
        UtilsTestVtable::<i64>::construct(this as *mut UtilsTestVtable<i64>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i64>::destroy(this as *mut UtilsTestVtable<i64>); }
}

impl UtilsTestSaturateAddTestVtable<isize> {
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
        UtilsTestVtable::<isize>::construct(this as *mut UtilsTestVtable<isize>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<isize>::destroy(this as *mut UtilsTestVtable<isize>); }
}

impl UtilsTestSaturateAddTestVtable<i16> {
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
        UtilsTestVtable::<i16>::construct(this as *mut UtilsTestVtable<i16>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i16>::destroy(this as *mut UtilsTestVtable<i16>); }
}

impl UtilsTestSaturateAddTestVtable<i8> {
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
        UtilsTestVtable::<i8>::construct(this as *mut UtilsTestVtable<i8>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<i8>::destroy(this as *mut UtilsTestVtable<i8>); }
}

impl UtilsTestSaturateAddTestVtable<u8> {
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
                            Message::shl_2::<u8, CharTraitsI8>(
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
                                            Message::shl_2::<u8, CharTraitsI8>(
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
        UtilsTestVtable::<u8>::construct(this as *mut UtilsTestVtable<u8>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u8>::destroy(this as *mut UtilsTestVtable<u8>); }
}

impl UtilsTestSaturateAddTestVtable<u32> {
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
        UtilsTestVtable::<u32>::construct(this as *mut UtilsTestVtable<u32>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u32>::destroy(this as *mut UtilsTestVtable<u32>); }
}

impl UtilsTestSaturateAddTestVtable<u64> {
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
        UtilsTestVtable::<u64>::construct(this as *mut UtilsTestVtable<u64>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u64>::destroy(this as *mut UtilsTestVtable<u64>); }
}

impl UtilsTestSaturateAddTestVtable<usize> {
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
        UtilsTestVtable::<usize>::construct(this as *mut UtilsTestVtable<usize>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<usize>::destroy(this as *mut UtilsTestVtable<usize>); }
}

impl UtilsTestSaturateAddTestVtable<u16> {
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
        UtilsTestVtable::<u16>::construct(this as *mut UtilsTestVtable<u16>);
        (*this).base.base.vptr = &raw const UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UtilsTestVtable::<u16>::destroy(this as *mut UtilsTestVtable<u16>); }
}

pub static GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_add_registered() {
    *GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64>::register_str_12::<
            UtilsTestSaturateAddTestVtable<i8>,
            TypesI16I64,
            UtilsTestSaturateAddTestVtable<u8>,
            TypesU16I64,
            UtilsTestSaturateAddTestVtable<i16>,
            TypesI32I64,
            UtilsTestSaturateAddTestVtable<u16>,
            TypesU32I64,
            UtilsTestSaturateAddTestVtable<i32>,
            TypesIsizeI64,
            UtilsTestSaturateAddTestVtable<u32>,
            TypesUsizeI64,
            UtilsTestSaturateAddTestVtable<isize>,
            TypesI64,
            UtilsTestSaturateAddTestVtable<usize>,
            UtilsTestSaturateAddTestVtable<i64>,
            UtilsTestSaturateAddTestVtable<u64>,
            UtilsTestSaturateAddTestVtable<i8>,
            UtilsTestSaturateAddTestVtable<u8>,
            UtilsTestSaturateAddTestVtable<i16>,
            UtilsTestSaturateAddTestVtable<u16>,
            UtilsTestSaturateAddTestVtable<i32>,
            UtilsTestSaturateAddTestVtable<u32>,
            UtilsTestSaturateAddTestVtable<isize>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    97,
                );
                t_2.live()
            },
            c"UtilsTest".as_ptr(),
            c"SaturateAdd".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64, TypesI16I64>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateAddTestVtable<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<i32> {
            destroy: UtilsTestSaturateAddTestVtable::<i32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<i64> {
            destroy: UtilsTestSaturateAddTestVtable::<i64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE: rt::Const<
    (rt::VTable<UtilsTestSaturateAddTestVtable_2<isize>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestSaturateAddTestVtable_2::<isize> {
        destroy: UtilsTestSaturateAddTestVtable::<isize>::destroy,
        delete: |p0| unsafe {
            UtilsTestSaturateAddTestVtable::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestSaturateAddTestVtable::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<i16> {
            destroy: UtilsTestSaturateAddTestVtable::<i16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<i8> {
            destroy: UtilsTestSaturateAddTestVtable::<i8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<u8> {
            destroy: UtilsTestSaturateAddTestVtable::<u8>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<u32> {
            destroy: UtilsTestSaturateAddTestVtable::<u32>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<u64> {
            destroy: UtilsTestSaturateAddTestVtable::<u64>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE: rt::Const<
    (rt::VTable<UtilsTestSaturateAddTestVtable_2<usize>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UtilsTestSaturateAddTestVtable_2::<usize> {
        destroy: UtilsTestSaturateAddTestVtable::<usize>::destroy,
        delete: |p0| unsafe {
            UtilsTestSaturateAddTestVtable::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UtilsTestSaturateAddTestVtable::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UtilsTestSaturateAddTestVtable_2::<u16> {
            destroy: UtilsTestSaturateAddTestVtable::<u16>::destroy,
            delete: |p0| unsafe {
                UtilsTestSaturateAddTestVtable::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UtilsTestSaturateAddTestVtable::<u16>::test_body,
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg*".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abc*".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"*".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-~".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-abcdefgh".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abdefg".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-abcdefg".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-abcdefg*".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-abc*".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-*".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"~".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefg".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"abcdefgh".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"*".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"-*".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"a".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        149,
                        <basic_string<i8>>::to_string_view({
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
            unique_copy_of::<i8, basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"abcdefgh".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
            UniqueArray::<i8, *const i8>::construct_2(name, t.live());
        }
        let _name = rt::guard(name);
        rt::local!(filter, UniqueArray<i8, *const i8>);
        {
            rt::temp!(t, UniqueArray<i8>);
            unique_copy_of::<i8, basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                t.p(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"abcdefgh*".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            );
            UniqueArray::<i8, *const i8>::construct_2(filter, t.live());
        }
        let _filter = rt::guard(filter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(passes_filter(
                        basic_string_view::<i8, CharTraitsI8>::with_s(
                            UniqueArray::<i8, *const i8>::begin(name),
                            UniqueArray::<i8, *const i8>::size(name)
                        ),
                        basic_string_view::<i8, CharTraitsI8>::with_s(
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestPassesFilterTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PassesFilterTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrUtilsTestPassesFilterTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestPassesFilterTestTest>>(
                    TestFactoryImplVtable::<UtilsTestPassesFilterTestTest>::new_utils_test_passes_filter_test_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestPassesFilterTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_PASSES_FILTER_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        178,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        179,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        182,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        195,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        198,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        219,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        222,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        223,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestIsInBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrUtilsTestIsInBoundsTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<UtilsTestIsInBoundsTest>>(TestFactoryImplVtable::<
                        UtilsTestIsInBoundsTest,
                    >::new_utils_test_is_in_bounds_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestIsInBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_IS_IN_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestUtils1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Utils1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrUtilsTestUtils1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestUtils1Test>>(TestFactoryImplVtable::<
                    UtilsTestUtils1Test,
                >::new_utils_test_utils1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestUtils1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_UTILS1_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            BitSetComputerBool::word_count::<{ BitSetComputerBool::ITEMS_PER_WORD }>(0),
            c"0 == BoolComputer::word_count(0)"
        );
        check_eq!(
            1,
            BitSetComputerBool::word_count::<{ BitSetComputerBool::ITEMS_PER_WORD }>(8),
            c"1 == BoolComputer::word_count(8)"
        );
        check_eq!(
            2,
            BitSetComputerBool::word_count::<{ BitSetComputerBool::ITEMS_PER_WORD }>(50),
            c"2 == BoolComputer::word_count(50)"
        );
        check_eq!(
            0,
            BitSetComputerBool::index::<{ BitSetComputerBool::ITEMS_PER_WORD }>(0, 8),
            c"0 == BoolComputer::index(0, 8)"
        );
        check_eq!(
            100,
            BitSetComputerBool::index::<{ BitSetComputerBool::ITEMS_PER_WORD }>(100, 8),
            c"100 == BoolComputer::index(100, 8)"
        );
        check_eq!(
            1,
            BitSetComputerBool::index::<{ BitSetComputerBool::ITEMS_PER_WORD }>(0, 40),
            c"1 == BoolComputer::index(0, 40)"
        );
        let mut data: u32 = 0;
        data = BitSetComputerBool::encode(data, 1, true);
        data = BitSetComputerBool::encode(data, 4, true);
        check!(BitSetComputerBool::decode(data, 1), c"BoolComputer::decode(data, 1)");
        check!(BitSetComputerBool::decode(data, 4), c"BoolComputer::decode(data, 4)");
        check!(!BitSetComputerBool::decode(data, 0), c"!BoolComputer::decode(data, 0)");
        check!(!BitSetComputerBool::decode(data, 2), c"!BoolComputer::decode(data, 2)");
        check!(!BitSetComputerBool::decode(data, 3), c"!BoolComputer::decode(data, 3)");
        // Lets store 2 bits per item with 3000 items and verify the values are
        // correct.
        let words: i32 = 750;
        check_eq!(
            words,
            BitSetComputerU8::word_count::<{ BitSetComputerU8::ITEMS_PER_WORD }>(3000),
            c"words == TwoBits::word_count(3000)"
        );
        let offset: i32 = 10;
        let mut buffer = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut buffer, (offset + words) as usize);
        let _buffer = rt::guard(&raw mut buffer);
        for i in 0..words {
            let index = BitSetComputerU8::index::<{ BitSetComputerU8::ITEMS_PER_WORD }>(offset, i);
            let mut data = *<UniqueArray<u8>>::index(&raw const buffer, index as usize);
            data = BitSetComputerU8::encode(data, i, (i % 4) as u8);
            *<UniqueArray<u8>>::index(&raw const buffer, index as usize) = data;
        }
        for i in 0..words {
            let index = BitSetComputerU8::index::<{ BitSetComputerU8::ITEMS_PER_WORD }>(offset, i);
            let mut data = *<UniqueArray<u8>>::index(&raw const buffer, index as usize);
            let _cmp = cmp_eq_impl_i32_2(i % 4, BitSetComputerU8::decode(data, i));
            rt::check!(_cmp, v8_fatal, c"i % 4 == TwoBits::decode(data, i)");
        }
    }
}

pub static UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_bit_set_computer_test_test_info() {
    *UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestBitSetComputerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitSetComputer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                293,
            ),
            UniquePtrUtilsTestBitSetComputerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestBitSetComputerTest>>(
                    TestFactoryImplVtable::<UtilsTestBitSetComputerTest>::new_utils_test_bit_set_computer_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestBitSetComputerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_BIT_SET_COMPUTER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestSNPrintFTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SNPrintF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                335,
            ),
            UniquePtrUtilsTestSNPrintFTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestSNPrintFTest>>(TestFactoryImplVtable::<
                    UtilsTestSNPrintFTest,
                >::new_utils_test_sn_print_f_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_MARKER: i8 = 42;

impl UtilsTestSNPrintFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_SN_PRINT_F_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let area1 = rt::operator_new(size_of::<[u8; 512]>()) as *mut u8;
        let area2 = rt::operator_new(size_of::<[u8; 512]>()) as *mut u8;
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
            rt::operator_delete(area1 as *mut rt::c_void);
        }
        if !area2.is_null() {
            rt::operator_delete(area2 as *mut rt::c_void);
        }
    }
}

pub static UTILS_TEST_MEM_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_mem_move_test_test_info() {
    *UTILS_TEST_MEM_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestMemMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrUtilsTestMemMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestMemMoveTest>>(TestFactoryImplVtable::<
                    UtilsTestMemMoveTest,
                >::new_utils_test_mem_move_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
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
        (*this).base.vptr = &raw const UTILS_TEST_MEM_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestCollectorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrUtilsTestCollectorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestCollectorTest>>(TestFactoryImplVtable::<
                    UtilsTestCollectorTest,
                >::new_utils_test_collector_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_COLLECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(SequenceCollectorVtable<i32>, collector = SequenceCollectorVtable::<i32>::new(8));
        let loops: i32 = 5000;
        let max_sequence_size: i32 = 13;
        let mut total_length: usize = 0;
        for loop_ in 0..loops {
            let seq_length = loop_ % max_sequence_size;
            SequenceCollectorVtable::<i32>::start_sequence(&raw mut collector);
            for j in 0..seq_length {
                Collector::<i32>::add(&raw mut collector.base, j);
            }
            let sequence = SequenceCollectorVtable::<i32>::end_sequence(&raw mut collector);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestSequenceCollectorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SequenceCollector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                406,
            ),
            UniquePtrUtilsTestSequenceCollectorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestSequenceCollectorTest>>(
                    TestFactoryImplVtable::<UtilsTestSequenceCollectorTest>::new_utils_test_sequence_collector_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestSequenceCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UTILS_TEST_SEQUENCE_COLLECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(SequenceCollectorVtable<i8>, collector = SequenceCollectorVtable::<i8>::new(16));
        SequenceCollectorVtable::<i8>::start_sequence(&raw mut collector);
        Collector::<i8>::add(&raw mut collector.base, b'0' as i8);
        Collector::<i8>::add_block(
            &raw mut collector.base,
            ConstVector::<i8>::with_data(c"12345678901234567890123456789012".as_ptr(), 32),
        );
        let seq = SequenceCollectorVtable::<i8>::end_sequence(&raw mut collector);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestSequenceCollectorRegressionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SequenceCollectorRegression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                435,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                435,
            ),
            UniquePtrUtilsTestSequenceCollectorRegressionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestSequenceCollectorRegressionTest>>(TestFactoryImplVtable::<UtilsTestSequenceCollectorRegressionTest>::new_utils_test_sequence_collector_regression_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UtilsTestSequenceCollectorRegressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            vec = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[11i32, 22, 33, 44] as *const [i32; 4] as *const i32,
                __size: 4
            })
        );
        VectorI32Allocator::push_back_move_move(vec, 55);
        VectorI32Allocator::push_back_move_move(vec, 66);
        for i in rt::each(VectorI32Allocator::begin(vec).__i, VectorI32Allocator::end(vec).__i) {
            *i = (*i).wrapping_add(1);
        }
        let mut j: i32 = 12;
        for i in rt::values(VectorI32Allocator::begin(vec).__i, VectorI32Allocator::end(vec).__i) {
            check_eq!(j, i, c"j == i");
            j = j.wrapping_add(11);
        }
    }
}

pub static UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_utils_test_c_plus_plus11_features_test_test_info() {
    *UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUtilsTestCPlusPlus11FeaturesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CPlusPlus11Features".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrUtilsTestCPlusPlus11FeaturesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UtilsTestCPlusPlus11FeaturesTest>>(TestFactoryImplVtable::<UtilsTestCPlusPlus11FeaturesTest>::new_utils_test_c_plus_plus11_features_test());
                t_4.live()
            }) as *mut TestFactoryBase,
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
        (*this).base.vptr = &raw const UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_VTABLE.0.0.slots as *const rt::Table;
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
