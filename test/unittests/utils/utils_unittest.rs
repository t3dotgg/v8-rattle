// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/utils-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::strncmp;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrUtilsTestBitSetComputerTest, UniquePtrUtilsTestCPlusPlus11FeaturesTest, UniquePtrUtilsTestCollectorTest,
    UniquePtrUtilsTestIsInBoundsTest, UniquePtrUtilsTestMemMoveTest, UniquePtrUtilsTestPassesFilterTestTest,
    UniquePtrUtilsTestSNPrintFTest, UniquePtrUtilsTestSequenceCollectorRegressionTest,
    UniquePtrUtilsTestSequenceCollectorTest, UniquePtrUtilsTestUtils1Test, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitSetComputer;
use crate::src::base::bounds::is_in_bounds_usize;
use crate::src::base::logging::{check, check_eq, check_eq_2, fatal, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::Vector;
use crate::src::numbers::conversions::{fast_d2_i, fast_d2_i_checked};
use crate::src::utils::memcopy::mem_move;
use crate::src::utils::utils::{passes_filter, saturate_add};
use crate::test_::common::collector::{Collector, SequenceCollector};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32;
use crate::test_::unittests::copies::src::utils::utils::{
    saturate_add_i16, saturate_add_i32, saturate_add_i64, saturate_add_i8, saturate_add_isize, saturate_add_u32,
    saturate_add_u64, saturate_add_u8, saturate_add_usize, saturate_sub_i16, saturate_sub_i32, saturate_sub_i64,
    saturate_sub_i8, saturate_sub_isize, saturate_sub_u16, saturate_sub_u32, saturate_sub_u64, saturate_sub_u8,
    saturate_sub_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
    expect_eq_3, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_10, Construct_9, SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest,
    generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16, TypesI64, TypesI8, TypesIsizeI64, TypesU32I64, TypesU64, TypesU8, TypesUsizeI64,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] UtilsTest<T>, base: Test);

impl UtilsTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_I32_VTABLE));
    }
}

impl<T: Copy> UtilsTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

impl UtilsTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_I64_VTABLE));
    }
}

impl UtilsTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_ISIZE_VTABLE));
    }
}

impl UtilsTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_I16_VTABLE));
    }
}

impl UtilsTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_I8_VTABLE));
    }
}

impl UtilsTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_U8_VTABLE));
    }
}

impl UtilsTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_U32_VTABLE));
    }
}

impl UtilsTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_U64_VTABLE));
    }
}

impl UtilsTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_USIZE_VTABLE));
    }
}

impl UtilsTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_U16_VTABLE));
    }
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
    pub _of: PhantomData<T>,
}

pub static UTILS_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<i64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<isize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<i16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<u64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static UTILS_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UtilsTestVtable::<u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateSubTest<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] UtilsTestSaturateSubTest<gtest_TypeParam_>, base: UtilsTest<gtest_TypeParam_>);

impl UtilsTestSaturateSubTest<i32> {
    pub unsafe fn test_body(&self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(min, 0)),
            min.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(max, 0)),
            max.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(max, min)),
            max.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(min, max)),
            min.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(min, max / 3)),
            min.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i32(min.wrapping_add(1), 2)),
            min.p(),
            i32,
            i32,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(min, min)),
                Ptr::to(&mut 0),
                i32,
                i32,
                c"SaturateSub<TypeParam>(min, min)",
                c"static_cast<TypeParam>(0)",
                c"../../test/unittests/utils/utils-unittest.cc",
                56
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(0, min)),
                max.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(0, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                57
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(max / 3, min)),
                max.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(max / 3, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                58
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(max / 5, min)),
                max.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(max / 5, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                59
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(min / 3, max)),
                min.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(min / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                60
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(min / 9, max)),
                min.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(min / 9, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                61
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(max, min / 3)),
                max.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(max, min / 3)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                62
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(min, max / 3)),
                min.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(min, max / 3)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                63
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i32(max / 3 * 2, min / 2)),
                max.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                64
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_i32(min / 3 * 2, max / 2)),
                min.p(),
                i32,
                i32,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                65
            );
        }
        let mut test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_i32(x, y)),
                                        Ptr::to(&mut x.wrapping_sub(y)),
                                        i32,
                                        i32,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        89
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> UtilsTestSaturateSubTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { UtilsTest::<gtest_TypeParam_>::destroy(self); }
}

impl UtilsTestSaturateSubTest<i64> {
    pub unsafe fn test_body(&self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(min, 0)),
            min.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(max, 0)),
            max.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(max, min)),
            max.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(min, max)),
            min.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(min, max / 3)),
            min.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i64(min.wrapping_add(1), 2)),
            min.p(),
            i64,
            i64,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(min, min)),
                Ptr::to(&mut 0),
                i64,
                i64,
                c"SaturateSub<TypeParam>(min, min)",
                c"static_cast<TypeParam>(0)",
                c"../../test/unittests/utils/utils-unittest.cc",
                56
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(0, min)),
                max.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(0, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                57
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(max / 3, min)),
                max.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(max / 3, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                58
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(max / 5, min)),
                max.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(max / 5, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                59
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(min / 3, max)),
                min.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(min / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                60
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(min / 9, max)),
                min.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(min / 9, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                61
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(max, min / 3)),
                max.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(max, min / 3)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                62
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(min, max / 3)),
                min.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(min, max / 3)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                63
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i64(max / 3 * 2, min / 2)),
                max.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                64
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_i64(min / 3 * 2, max / 2)),
                min.p(),
                i64,
                i64,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                65
            );
        }
        let mut test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_i64(x, y)),
                                        Ptr::to(&mut x.wrapping_sub(y)),
                                        i64,
                                        i64,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        89
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<isize> {
    pub unsafe fn test_body(&self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min, 0)".p(), c"min".p(), saturate_sub_isize(min, 0), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max, 0)".p(), c"max".p(), saturate_sub_isize(max, 0), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        50,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max, min)".p(), c"max".p(), saturate_sub_isize(max, min), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        51,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min, max)".p(), c"min".p(), saturate_sub_isize(min, max), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        52,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min, max / 3)".p(), c"min".p(), saturate_sub_isize(min, max / 3), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        53,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min + 1, 2)".p(), c"min".p(), saturate_sub_isize(min.wrapping_add(1), 2), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        54,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min, min)".p(), c"static_cast<TypeParam>(0)".p(), saturate_sub_isize(min, min), 0));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            56,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(0, min)".p(), c"max".p(), saturate_sub_isize(0, min), max));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            57,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max / 3, min)".p(), c"max".p(), saturate_sub_isize(max / 3, min), max));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            58,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max / 5, min)".p(), c"max".p(), saturate_sub_isize(max / 5, min), max));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            59,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min / 3, max)".p(), c"min".p(), saturate_sub_isize(min / 3, max), min));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            60,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min / 9, max)".p(), c"min".p(), saturate_sub_isize(min / 9, max), min));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            61,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max, min / 3)".p(), c"max".p(), saturate_sub_isize(max, min / 3), max));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            62,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min, max / 3)".p(), c"min".p(), saturate_sub_isize(min, max / 3), min));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            63,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".p(), c"max".p(), saturate_sub_isize(max / 3 * 2, min / 2), max));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            64,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".p(), c"min".p(), saturate_sub_isize(min / 3 * 2, max / 2), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        65,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut test_cases: [isize; 13] =
            [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateSub<TypeParam>(x, y)".p(), c"x - y".p(), saturate_sub_isize(x, y), x.wrapping_sub(y)));
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/utils/utils-unittest.cc".p(),
                                                89,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<i16> {
    pub unsafe fn test_body(&self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(min, 0)),
            min.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(max, 0)),
            max.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(max, min)),
            max.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(min, max)),
            min.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(min, (max as i32 / 3) as i16)),
            min.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_i16(min.wrapping_add(1), 2)),
            min.p(),
            i16,
            i16,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16(min, min)),
                Ptr::to(&mut 0),
                i16,
                i16,
                c"SaturateSub<TypeParam>(min, min)",
                c"static_cast<TypeParam>(0)",
                c"../../test/unittests/utils/utils-unittest.cc",
                56
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16(0, min)),
                max.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(0, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                57
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16((max as i32 / 3) as i16, min)),
                max.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(max / 3, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                58
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16((max as i32 / 5) as i16, min)),
                max.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(max / 5, min)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                59
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16((min as i32 / 3) as i16, max)),
                min.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(min / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                60
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16((min as i32 / 9) as i16, max)),
                min.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(min / 9, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                61
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16(max, (min as i32 / 3) as i16)),
                max.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(max, min / 3)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                62
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16(min, (max as i32 / 3) as i16)),
                min.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(min, max / 3)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                63
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_i16((max as i32 / 3 * 2) as i16, (min as i32 / 2) as i16)),
                max.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)",
                c"max",
                c"../../test/unittests/utils/utils-unittest.cc",
                64
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_i16((min as i32 / 3 * 2) as i16, (max as i32 / 2) as i16)),
                min.p(),
                i16,
                i16,
                c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                65
            );
        }
        let mut test_cases: [i16; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_i16(x, y)),
                                        Ptr::to(&mut (x as i32 - y as i32)),
                                        i16,
                                        i32,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        89
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<i8> {
    pub unsafe fn test_body(&self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min, 0)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8(min, 0)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max, 0)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8(max, 0)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        50,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max, min)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8(max, min)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        51,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min, max)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8(min, max)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        52,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min, max / 3)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8(min, (max as i32 / 3) as i8)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        53,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min + 1, 2)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8(min.wrapping_add(1), 2)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        54,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min, min)".p(), c"static_cast<TypeParam>(0)".p(), Ptr::to(&mut saturate_sub_i8(min, min)), Ptr::to(&mut 0)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            56,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(0, min)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8(0, min)), max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            57,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max / 3, min)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8((max as i32 / 3) as i8, min)), max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            58,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max / 5, min)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8((max as i32 / 5) as i8, min)), max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            59,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min / 3, max)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8((min as i32 / 3) as i8, max)), min.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            60,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min / 9, max)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8((min as i32 / 9) as i8, max)), min.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            61,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max, min / 3)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8(max, (min as i32 / 3) as i8)), max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            62,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min, max / 3)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8(min, (max as i32 / 3) as i8)), min.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            63,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(max / 3 * 2, min / 2)".p(), c"max".p(), Ptr::to(&mut saturate_sub_i8((max as i32 / 3 * 2) as i8, (min as i32 / 2) as i8)), max.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            64,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateSub<TypeParam>(min / 3 * 2, max / 2)".p(), c"min".p(), Ptr::to(&mut saturate_sub_i8((min as i32 / 3 * 2) as i8, (max as i32 / 2) as i8)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        65,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut test_cases: [i8; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_i8(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_i8(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_i8(x, y)),
                                        Ptr::to(&mut (x as i32 - y as i32)),
                                        i8,
                                        i32,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        89
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<u8> {
    pub unsafe fn test_body(&self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(min, 0)),
            min.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(max, 0)),
            max.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(max, min)),
            max.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(min, max)),
            min.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(min, (max as i32 / 3) as u8)),
            min.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u8(min.wrapping_add(1), 2)),
            min.p(),
            u8,
            u8,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_u8(min, min)),
                min.p(),
                u8,
                u8,
                c"SaturateSub<TypeParam>(min, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                67
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u8(0, min)),
                min.p(),
                u8,
                u8,
                c"SaturateSub<TypeParam>(0, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                68
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u8(0, max)),
                min.p(),
                u8,
                u8,
                c"SaturateSub<TypeParam>(0, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                69
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u8((max as i32 / 3) as u8, max)),
                min.p(),
                u8,
                u8,
                c"SaturateSub<TypeParam>(max / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                70
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_u8(max.wrapping_sub(3), max)),
                min.p(),
                u8,
                u8,
                c"SaturateSub<TypeParam>(max - 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                71
            );
        }
        let mut test_cases: [u8; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_3(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_u8(x, y)),
                                        Ptr::to(&mut if y > x { min as i32 } else { x as i32 - y as i32 }),
                                        u8,
                                        i32,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"y > x ? min : x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        91
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<u32> {
    pub unsafe fn test_body(&self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(min, 0)),
            min.p(),
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(max, 0)),
            max.p(),
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(max, min)),
            max.p(),
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(min, max)),
            min.p(),
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(min, max / 3)),
            min.p(),
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_sub_u32(min.wrapping_add(1), 2)),
            min.p(),
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq_3!(
                Ptr::to(&mut saturate_sub_u32(min, min)),
                min.p(),
                c"SaturateSub<TypeParam>(min, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                67
            );
            expect_eq_3!(
                Ptr::to(&mut saturate_sub_u32(0, min)),
                min.p(),
                c"SaturateSub<TypeParam>(0, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                68
            );
            expect_eq_3!(
                Ptr::to(&mut saturate_sub_u32(0, max)),
                min.p(),
                c"SaturateSub<TypeParam>(0, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                69
            );
            expect_eq_3!(
                Ptr::to(&mut saturate_sub_u32(max / 3, max)),
                min.p(),
                c"SaturateSub<TypeParam>(max / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                70
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"SaturateSub<TypeParam>(max - 3, max)".p(), c"min".p(), Ptr::to(&mut saturate_sub_u32(max.wrapping_sub(3), max)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        71,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"SaturateSub<TypeParam>(x, y)".p(), c"y > x ? min : x - y".p(), Ptr::to(&mut saturate_sub_u32(x, y)), Ptr::to(&mut if y > x { min } else { x.wrapping_sub(y) })));
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/utils/utils-unittest.cc".p(),
                                                91,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<u64> {
    pub unsafe fn test_body(&self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(min, 0)),
            min.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(max, 0)),
            max.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(max, min)),
            max.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(min, max)),
            min.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(min, max / 3)),
            min.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u64(min.wrapping_add(1), 2)),
            min.p(),
            u64,
            u64,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_u64(min, min)),
                min.p(),
                u64,
                u64,
                c"SaturateSub<TypeParam>(min, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                67
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u64(0, min)),
                min.p(),
                u64,
                u64,
                c"SaturateSub<TypeParam>(0, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                68
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u64(0, max)),
                min.p(),
                u64,
                u64,
                c"SaturateSub<TypeParam>(0, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                69
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u64(max / 3, max)),
                min.p(),
                u64,
                u64,
                c"SaturateSub<TypeParam>(max / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                70
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_u64(max.wrapping_sub(3), max)),
                min.p(),
                u64,
                u64,
                c"SaturateSub<TypeParam>(max - 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                71
            );
        }
        let mut test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_u64(x, y)),
                                        Ptr::to(&mut if y > x { min } else { x.wrapping_sub(y) }),
                                        u64,
                                        u64,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"y > x ? min : x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        91
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<usize> {
    pub unsafe fn test_body(&self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(min, 0)),
            min.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(max, 0)),
            max.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(max, min)),
            max.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(min, max)),
            min.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(min, max / 3)),
            min.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_usize(min.wrapping_add(1), 2)),
            min.p(),
            usize,
            usize,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_usize(min, min)),
                min.p(),
                usize,
                usize,
                c"SaturateSub<TypeParam>(min, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                67
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_usize(0, min)),
                min.p(),
                usize,
                usize,
                c"SaturateSub<TypeParam>(0, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                68
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_usize(0, max)),
                min.p(),
                usize,
                usize,
                c"SaturateSub<TypeParam>(0, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                69
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_usize(max / 3, max)),
                min.p(),
                usize,
                usize,
                c"SaturateSub<TypeParam>(max / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                70
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_usize(max.wrapping_sub(3), max)),
                min.p(),
                usize,
                usize,
                c"SaturateSub<TypeParam>(max - 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                71
            );
        }
        let mut test_cases: [usize; 13] =
            [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_usize(x, y)),
                                        Ptr::to(&mut if y > x { min } else { x.wrapping_sub(y) }),
                                        usize,
                                        usize,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"y > x ? min : x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        91
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE));
    }
}

impl UtilsTestSaturateSubTest<u16> {
    pub unsafe fn test_body(&self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(min, 0)),
            min.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(min, 0)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(max, 0)),
            max.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(max, 0)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            50
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(max, min)),
            max.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(max, min)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(min, max)),
            min.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(min, max)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            52
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(min, (max as i32 / 3) as u16)),
            min.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(min, max / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            53
        );
        expect_eq!(
            Ptr::to(&mut saturate_sub_u16(min.wrapping_add(1), 2)),
            min.p(),
            u16,
            u16,
            c"SaturateSub<TypeParam>(min + 1, 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            54
        );
        {
            expect_eq!(
                Ptr::to(&mut saturate_sub_u16(min, min)),
                min.p(),
                u16,
                u16,
                c"SaturateSub<TypeParam>(min, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                67
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u16(0, min)),
                min.p(),
                u16,
                u16,
                c"SaturateSub<TypeParam>(0, min)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                68
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u16(0, max)),
                min.p(),
                u16,
                u16,
                c"SaturateSub<TypeParam>(0, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                69
            );
            expect_eq!(
                Ptr::to(&mut saturate_sub_u16((max as i32 / 3) as u16, max)),
                min.p(),
                u16,
                u16,
                c"SaturateSub<TypeParam>(max / 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                70
            );
            expect_eq_2!(
                Ptr::to(&mut saturate_sub_u16(max.wrapping_sub(3), max)),
                min.p(),
                u16,
                u16,
                c"SaturateSub<TypeParam>(max - 3, max)",
                c"min",
                c"../../test/unittests/utils/utils-unittest.cc",
                71
            );
        }
        let mut test_cases: [u16; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        86,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    87,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_sub_u16(x, y)),
                                        Ptr::to(&mut if y > x { min as i32 } else { x as i32 - y as i32 }),
                                        u16,
                                        i32,
                                        c"SaturateSub<TypeParam>(x, y)",
                                        c"y > x ? min : x - y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        91
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE));
    }
}

pub static GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_sub_registered() {
    *GTEST_UTILS_TEST_SATURATE_SUB_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/utils/utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 46));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64, TypesIsizeI64>());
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
        >(a, t_2.p(), c"UtilsTest".p(), c"SaturateSub".p(), 0, t_3)
    };
}

rt::forward!(UtilsTestSaturateSubTest<i32> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<i64> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<isize> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<i16> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<i8> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<u8> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<u32> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<u64> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<usize> as Construct_10: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateSubTest<u16> as Construct_10: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateSubTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateSubTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_SUB_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i32> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i64> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<isize> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i16> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<i8> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u32> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u64> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<usize> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_SUB_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateSubTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateSubTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTest<gtest_TypeParam_> {
    pub base: UtilsTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] UtilsTestSaturateAddTest<gtest_TypeParam_>, base: UtilsTest<gtest_TypeParam_>);

impl UtilsTestSaturateAddTest<i32> {
    pub unsafe fn test_body(&self) {
        let min: i32 = i32::MIN;
        let max: i32 = i32::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(min, min)),
            min.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(max, max)),
            max.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(min, min / 3)),
            min.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(max / 8 * 7, max / 3 * 2)),
            max.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(min / 3 * 2, min / 8 * 7)),
            min.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(max / 20 * 18, max / 25 * 18)),
            max.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(min / 3 * 2, min / 3 * 2)),
            min.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(max.wrapping_sub(1), 2)),
            max.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i32(max.wrapping_sub(100), 101)),
            max.p(),
            i32,
            i32,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [i32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_i32(x, y)),
                                        Ptr::to(&mut x.wrapping_add(y)),
                                        i32,
                                        i32,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> UtilsTestSaturateAddTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { UtilsTest::<gtest_TypeParam_>::destroy(self); }
}

impl UtilsTestSaturateAddTest<i64> {
    pub unsafe fn test_body(&self) {
        let min: i64 = i64::MIN;
        let max: i64 = i64::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(min, min)),
            min.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(max, max)),
            max.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(min, min / 3)),
            min.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(max / 8 * 7, max / 3 * 2)),
            max.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(min / 3 * 2, min / 8 * 7)),
            min.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(max / 20 * 18, max / 25 * 18)),
            max.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(min / 3 * 2, min / 3 * 2)),
            min.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(max.wrapping_sub(1), 2)),
            max.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i64(max.wrapping_sub(100), 101)),
            max.p(),
            i64,
            i64,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [i64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_i64(x, y)),
                                        Ptr::to(&mut x.wrapping_add(y)),
                                        i64,
                                        i64,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<isize> {
    pub unsafe fn test_body(&self) {
        let min: isize = isize::MIN;
        let max: isize = isize::MAX;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(min, min)".p(), c"min".p(), saturate_add_isize(min, min), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        100,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(max, max)".p(), c"max".p(), saturate_add_isize(max, max), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        101,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(min, min / 3)".p(), c"min".p(), saturate_add_isize(min, min / 3), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".p(), c"max".p(), saturate_add_isize(max / 8 * 7, max / 3 * 2), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        103,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".p(), c"min".p(), saturate_add_isize(min / 3 * 2, min / 8 * 7), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".p(), c"max".p(), saturate_add_isize(max / 20 * 18, max / 25 * 18), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        105,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".p(), c"min".p(), saturate_add_isize(min / 3 * 2, min / 3 * 2), min));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        106,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(max - 1, 2)".p(), c"max".p(), saturate_add_isize(max.wrapping_sub(1), 2), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        107,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(max - 100, 101)".p(), c"max".p(), saturate_add_isize(max.wrapping_sub(100), 101), max));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        108,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut test_cases: [isize; 13] =
            [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"SaturateAdd<TypeParam>(x, y)".p(), c"x + y".p(), saturate_add_isize(x, y), x.wrapping_add(y)));
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/utils/utils-unittest.cc".p(),
                                                124,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<i16> {
    pub unsafe fn test_body(&self) {
        let min: i16 = i16::MIN;
        let max: i16 = i16::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_i16(min, min)),
            min.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16(max, max)),
            max.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16(min, (min as i32 / 3) as i16)),
            min.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16((max as i32 / 8 * 7) as i16, (max as i32 / 3 * 2) as i16)),
            max.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16((min as i32 / 3 * 2) as i16, (min as i32 / 8 * 7) as i16)),
            min.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16((max as i32 / 20 * 18) as i16, (max as i32 / 25 * 18) as i16)),
            max.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16((min as i32 / 3 * 2) as i16, (min as i32 / 3 * 2) as i16)),
            min.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16(max.wrapping_sub(1), 2)),
            max.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_i16(max.wrapping_sub(100), 101)),
            max.p(),
            i16,
            i16,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [i16; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_i16(x, y)),
                                        Ptr::to(&mut (x as i32 + y as i32)),
                                        i16,
                                        i32,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<i8> {
    pub unsafe fn test_body(&self) {
        let min: i8 = i8::MIN;
        let max: i8 = i8::MAX;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(min, min)".p(), c"min".p(), Ptr::to(&mut saturate_add_i8(min, min)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        100,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(max, max)".p(), c"max".p(), Ptr::to(&mut saturate_add_i8(max, max)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        101,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(min, min / 3)".p(), c"min".p(), Ptr::to(&mut saturate_add_i8(min, (min as i32 / 3) as i8)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)".p(), c"max".p(), Ptr::to(&mut saturate_add_i8((max as i32 / 8 * 7) as i8, (max as i32 / 3 * 2) as i8)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        103,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)".p(), c"min".p(), Ptr::to(&mut saturate_add_i8((min as i32 / 3 * 2) as i8, (min as i32 / 8 * 7) as i8)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)".p(), c"max".p(), Ptr::to(&mut saturate_add_i8((max as i32 / 20 * 18) as i8, (max as i32 / 25 * 18) as i8)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        105,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)".p(), c"min".p(), Ptr::to(&mut saturate_add_i8((min as i32 / 3 * 2) as i8, (min as i32 / 3 * 2) as i8)), min.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        106,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(max - 1, 2)".p(), c"max".p(), Ptr::to(&mut saturate_add_i8(max.wrapping_sub(1), 2)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        107,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"SaturateAdd<TypeParam>(max - 100, 101)".p(), c"max".p(), Ptr::to(&mut saturate_add_i8(max.wrapping_sub(100), 101)), max.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        108,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut test_cases: [i8; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_i8(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_i8(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_i8(x, y)),
                                        Ptr::to(&mut (x as i32 + y as i32)),
                                        i8,
                                        i32,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<u8> {
    pub unsafe fn test_body(&self) {
        let min: u8 = u8::MIN;
        let max: u8 = u8::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_u8(min, min)),
            min.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8(max, max)),
            max.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8(min, (min as i32 / 3) as u8)),
            min.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8((max as i32 / 8 * 7) as u8, (max as i32 / 3 * 2) as u8)),
            max.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8((min as i32 / 3 * 2) as u8, (min as i32 / 8 * 7) as u8)),
            min.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8((max as i32 / 20 * 18) as u8, (max as i32 / 25 * 18) as u8)),
            max.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8((min as i32 / 3 * 2) as u8, (min as i32 / 3 * 2) as u8)),
            min.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8(max.wrapping_sub(1), 2)),
            max.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u8(max.wrapping_sub(100), 101)),
            max.p(),
            u8,
            u8,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [u8; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_3(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_u8(x, y)),
                                        Ptr::to(&mut (x as i32 + y as i32)),
                                        u8,
                                        i32,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<u32> {
    pub unsafe fn test_body(&self) {
        let min: u32 = u32::MIN;
        let max: u32 = u32::MAX;
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(min, min)),
            min.p(),
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(max, max)),
            max.p(),
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(min, min / 3)),
            min.p(),
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(max / 8 * 7, max / 3 * 2)),
            max.p(),
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(min / 3 * 2, min / 8 * 7)),
            min.p(),
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(max / 20 * 18, max / 25 * 18)),
            max.p(),
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(min / 3 * 2, min / 3 * 2)),
            min.p(),
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(max.wrapping_sub(1), 2)),
            max.p(),
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq_3!(
            Ptr::to(&mut saturate_add_u32(max.wrapping_sub(100), 101)),
            max.p(),
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [u32; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"SaturateAdd<TypeParam>(x, y)".p(), c"x + y".p(), Ptr::to(&mut saturate_add_u32(x, y)), Ptr::to(&mut x.wrapping_add(y))));
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/utils/utils-unittest.cc".p(),
                                                124,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<u64> {
    pub unsafe fn test_body(&self) {
        let min: u64 = u64::MIN;
        let max: u64 = u64::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(min, min)),
            min.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(max, max)),
            max.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(min, min / 3)),
            min.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(max / 8 * 7, max / 3 * 2)),
            max.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(min / 3 * 2, min / 8 * 7)),
            min.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(max / 20 * 18, max / 25 * 18)),
            max.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(min / 3 * 2, min / 3 * 2)),
            min.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(max.wrapping_sub(1), 2)),
            max.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_u64(max.wrapping_sub(100), 101)),
            max.p(),
            u64,
            u64,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [u64; 13] = [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_u64(x, y)),
                                        Ptr::to(&mut x.wrapping_add(y)),
                                        u64,
                                        u64,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<usize> {
    pub unsafe fn test_body(&self) {
        let min: usize = usize::MIN;
        let max: usize = usize::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(min, min)),
            min.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(max, max)),
            max.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(min, min / 3)),
            min.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(max / 8 * 7, max / 3 * 2)),
            max.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(min / 3 * 2, min / 8 * 7)),
            min.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(max / 20 * 18, max / 25 * 18)),
            max.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(min / 3 * 2, min / 3 * 2)),
            min.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(max.wrapping_sub(1), 2)),
            max.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add_usize(max.wrapping_sub(100), 101)),
            max.p(),
            usize,
            usize,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [usize; 13] =
            [min / 23, max / 3, 63, min / 6, max / 55, min / 2, max / 2, 0, 1, 2, 3, 4, 42];
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add_usize(x, y)),
                                        Ptr::to(&mut x.wrapping_add(y)),
                                        usize,
                                        usize,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE));
    }
}

impl UtilsTestSaturateAddTest<u16> {
    pub unsafe fn test_body(&self) {
        let min: u16 = u16::MIN;
        let max: u16 = u16::MAX;
        expect_eq!(
            Ptr::to(&mut saturate_add(min, min)),
            min.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(min, min)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut saturate_add(max, max)),
            max.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(max, max)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            101
        );
        expect_eq!(
            Ptr::to(&mut saturate_add(min, (min as i32 / 3) as u16)),
            min.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(min, min / 3)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut saturate_add((max as i32 / 8 * 7) as u16, (max as i32 / 3 * 2) as u16)),
            max.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(max / 8 * 7, max / 3 * 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            103
        );
        expect_eq!(
            Ptr::to(&mut saturate_add((min as i32 / 3 * 2) as u16, (min as i32 / 8 * 7) as u16)),
            min.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 8 * 7)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut saturate_add((max as i32 / 20 * 18) as u16, (max as i32 / 25 * 18) as u16)),
            max.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(max / 20 * 18, max / 25 * 18)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            105
        );
        expect_eq!(
            Ptr::to(&mut saturate_add((min as i32 / 3 * 2) as u16, (min as i32 / 3 * 2) as u16)),
            min.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(min / 3 * 2, min / 3 * 2)",
            c"min",
            c"../../test/unittests/utils/utils-unittest.cc",
            106
        );
        expect_eq!(
            Ptr::to(&mut saturate_add(max.wrapping_sub(1), 2)),
            max.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(max - 1, 2)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            107
        );
        expect_eq!(
            Ptr::to(&mut saturate_add(max.wrapping_sub(100), 101)),
            max.p(),
            u16,
            u16,
            c"SaturateAdd<TypeParam>(max - 100, 101)",
            c"max",
            c"../../test/unittests/utils/utils-unittest.cc",
            108
        );
        let mut test_cases: [u16; 13] = [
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
        for x in rt::values_in(test_cases.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/utils/utils-unittest.cc".p(),
                        122,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(test_cases.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/utils/utils-unittest.cc".p(),
                                    123,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    expect_eq_2!(
                                        Ptr::to(&mut saturate_add(x, y)),
                                        Ptr::to(&mut (x as i32 + y as i32)),
                                        u16,
                                        i32,
                                        c"SaturateAdd<TypeParam>(x, y)",
                                        c"x + y",
                                        c"../../test/unittests/utils/utils-unittest.cc",
                                        124
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        UtilsTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE));
    }
}

pub static GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_utils_test_saturate_add_registered() {
    *GTEST_UTILS_TEST_SATURATE_ADD_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/utils/utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 97));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64, TypesIsizeI64>());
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
        >(a, t_2.p(), c"UtilsTest".p(), c"SaturateAdd".p(), 0, t_3)
    };
}

rt::forward!(UtilsTestSaturateAddTest<i32> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<i64> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<isize> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<i16> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<i8> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<u8> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<u32> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<u64> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<usize> as Construct_9: construct(&self) = Self::construct);
rt::forward!(UtilsTestSaturateAddTest<u16> as Construct_9: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestSaturateAddTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut UtilsTestSaturateAddTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static UTILS_TEST_SATURATE_ADD_TEST_I32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i32> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i64> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<isize> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i16> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_I8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<i8> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U8_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U32_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u32> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U64_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u64> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<usize> {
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
            _of: PhantomData,
        },
    },));

pub static UTILS_TEST_SATURATE_ADD_TEST_U16_VTABLE: rt::Const<(rt::VTable<UtilsTestSaturateAddTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSaturateAddTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UtilsTestPassesFilterTestTest {
    pub base: Test,
}

rt::derives!(UtilsTestPassesFilterTestTest, base: Test);

impl UtilsTestPassesFilterTestTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"abcdefg")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"abcdefg\")",
            130
        );
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"abcdefg*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"abcdefg*\")",
            131
        );
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"abc*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"abc*\")",
            132
        );
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"*\")",
            133
        );
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-~")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-~\")",
            134
        );
        expect_true!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-abcdefgh")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-abcdefgh\")",
            135
        );
        expect_true!(
            passes_filter(string_view::of(c"abdefg"), string_view::of(c"-")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abdefg\", \"-\")",
            136
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-abcdefg")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-abcdefg\")",
            137
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-abcdefg*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-abcdefg*\")",
            138
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-abc*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-abc*\")",
            139
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"-*")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"-*\")",
            140
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"~")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"~\")",
            141
        );
        expect_false!(
            passes_filter(
                string_view::of(c"abcdefg"),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"\")",
            142
        );
        expect_false!(
            passes_filter(string_view::of(c"abcdefg"), string_view::of(c"abcdefgh")),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"abcdefg\", \"abcdefgh\")",
            143
        );
        expect_true!(
            passes_filter(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"\", \"\")",
            145
        );
        expect_true!(
            passes_filter(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view::of(c"*")
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"\", \"*\")",
            146
        );
        expect_false!(
            passes_filter(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view::of(c"-")
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"\", \"-\")",
            147
        );
        expect_false!(
            passes_filter(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view::of(c"-*")
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"\", \"-*\")",
            148
        );
        expect_false!(
            passes_filter(
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view::of(c"a")
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter(\"\", \"a\")",
            149
        );
        // Copy the vectors to give ASan a chance to catch off-by-one OOB reads,
        // which are hidden when the string literal is embedded into the binary
        // and hence always null-terminated.
        rt::local!(name, UniqueArray<i8>);
        {
            rt::object!(
                UniqueArray<i8>,
                t = unique_copy_of::<string_view, i8, string_view>(string_view::of(c"abcdefgh"))
            );
            name.construct_2(t);
        }
        let _name = rt::guard(name);
        rt::local!(filter, UniqueArray<i8>);
        {
            rt::object!(
                UniqueArray<i8>,
                t = unique_copy_of::<string_view, i8, string_view>(string_view::of(c"abcdefgh*"))
            );
            filter.construct_2(t);
        }
        let _filter = rt::guard(filter);
        expect_true_2!(
            passes_filter(
                string_view::with_value(name.begin(), name.size()),
                string_view::with_value(filter.begin(), filter.size())
            ),
            c"../../test/unittests/utils/utils-unittest.cc",
            c"PassesFilter({name.begin(), name.size()}, {filter.begin(), filter.size()})",
            159
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PassesFilterTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    129,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                129,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestPassesFilterTestTest>(
                    TestFactoryImpl::<UtilsTestPassesFilterTestTest>::new_utils_test_passes_filter_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestPassesFilterTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_PASSES_FILTER_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestPassesFilterTestTestVtable {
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
pub struct UtilsTestIsInBoundsTest {
    pub base: Test,
}

rt::derives!(UtilsTestIsInBoundsTest, base: Test);

impl UtilsTestIsInBoundsTest {
    pub unsafe fn test_body(&self) {
        // for column consistency and terseness

        inb!(0, 0, 1, c"base::IsInBounds<size_t>(0, 0, 1)", 166);
        inb!(0, 1, 1, c"base::IsInBounds<size_t>(0, 1, 1)", 167);
        inb!(1, 0, 1, c"base::IsInBounds<size_t>(1, 0, 1)", 168);
        oob!(0, 2, 1, c"base::IsInBounds<size_t>(0, 2, 1)", 170);
        oob!(2, 0, 1, c"base::IsInBounds<size_t>(2, 0, 1)", 171);
        inb!(0, 0, 2, c"base::IsInBounds<size_t>(0, 0, 2)", 173);
        inb!(0, 1, 2, c"base::IsInBounds<size_t>(0, 1, 2)", 174);
        inb!(0, 2, 2, c"base::IsInBounds<size_t>(0, 2, 2)", 175);
        inb!(0, 0, 2, c"base::IsInBounds<size_t>(0, 0, 2)", 177);
        inb!(1, 0, 2, c"base::IsInBounds<size_t>(1, 0, 2)", 178);
        inb!(2, 0, 2, c"base::IsInBounds<size_t>(2, 0, 2)", 179);
        oob!(0, 3, 2, c"base::IsInBounds<size_t>(0, 3, 2)", 181);
        oob!(3, 0, 2, c"base::IsInBounds<size_t>(3, 0, 2)", 182);
        inb!(0, 1, 2, c"base::IsInBounds<size_t>(0, 1, 2)", 184);
        inb!(1, 1, 2, c"base::IsInBounds<size_t>(1, 1, 2)", 185);
        oob!(1, 2, 2, c"base::IsInBounds<size_t>(1, 2, 2)", 187);
        oob!(2, 1, 2, c"base::IsInBounds<size_t>(2, 1, 2)", 188);
        let max: usize = usize::MAX;
        let half = max / 2;
        // limit cases.
        inb!(0, 0, max, c"base::IsInBounds<size_t>(0, 0, max)", 194);
        inb!(0, 1, max, c"base::IsInBounds<size_t>(0, 1, max)", 195);
        inb!(1, 0, max, c"base::IsInBounds<size_t>(1, 0, max)", 196);
        inb!(max, 0, max, c"base::IsInBounds<size_t>(max, 0, max)", 197);
        inb!(0, max, max, c"base::IsInBounds<size_t>(0, max, max)", 198);
        inb!(max.wrapping_sub(1), 0, max, c"base::IsInBounds<size_t>(max - 1, 0, max)", 199);
        inb!(0, max.wrapping_sub(1), max, c"base::IsInBounds<size_t>(0, max - 1, max)", 200);
        inb!(max.wrapping_sub(1), 1, max, c"base::IsInBounds<size_t>(max - 1, 1, max)", 201);
        inb!(1, max.wrapping_sub(1), max, c"base::IsInBounds<size_t>(1, max - 1, max)", 202);
        inb!(half, half, max, c"base::IsInBounds<size_t>(half, half, max)", 204);
        inb!(half + 1, half, max, c"base::IsInBounds<size_t>(half + 1, half, max)", 205);
        inb!(half, half + 1, max, c"base::IsInBounds<size_t>(half, half + 1, max)", 206);
        oob!(max, 0, 0, c"base::IsInBounds<size_t>(max, 0, 0)", 208);
        oob!(0, max, 0, c"base::IsInBounds<size_t>(0, max, 0)", 209);
        oob!(max, 0, 1, c"base::IsInBounds<size_t>(max, 0, 1)", 210);
        oob!(0, max, 1, c"base::IsInBounds<size_t>(0, max, 1)", 211);
        oob!(max, 0, 2, c"base::IsInBounds<size_t>(max, 0, 2)", 212);
        oob!(0, max, 2, c"base::IsInBounds<size_t>(0, max, 2)", 213);
        oob!(max, 0, max.wrapping_sub(1), c"base::IsInBounds<size_t>(max, 0, max - 1)", 215);
        oob!(0, max, max.wrapping_sub(1), c"base::IsInBounds<size_t>(0, max, max - 1)", 216);
        // wraparound cases.
        oob!(max, 1, max, c"base::IsInBounds<size_t>(max, 1, max)", 219);
        oob!(1, max, max, c"base::IsInBounds<size_t>(1, max, max)", 220);
        oob!(max.wrapping_sub(1), 2, max, c"base::IsInBounds<size_t>(max - 1, 2, max)", 221);
        oob!(2, max.wrapping_sub(1), max, c"base::IsInBounds<size_t>(2, max - 1, max)", 222);
        oob!(half + 1, half + 1, max, c"base::IsInBounds<size_t>(half + 1, half + 1, max)", 223);
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_in_bounds_usize(half + 1, half + 1, max)),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/utils/utils-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"base::IsInBounds<size_t>(half + 1, half + 1, max)".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    224,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static UTILS_TEST_IS_IN_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_is_in_bounds_test_test_info() {
    *UTILS_TEST_IS_IN_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsInBounds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    162,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                162,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                162,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestIsInBoundsTest>(TestFactoryImpl::<
                    UtilsTestIsInBoundsTest,
                >::new_utils_test_is_in_bounds_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestIsInBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_IS_IN_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestIsInBoundsTestVtable {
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

// for column consistency and terseness
macro_rules! inb {
    ($x:expr, $y:expr, $z:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool(crate::src::base::bounds::is_in_bounds_usize($x, $y, $z)), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/utils/utils-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
pub(crate) use inb;

macro_rules! oob {
    ($x:expr, $y:expr, $z:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool(crate::src::base::bounds::is_in_bounds_usize($x, $y, $z)), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/utils/utils-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
pub(crate) use oob;

pub const AREA_SIZE: i32 = 512;

pub unsafe fn test_mem_move(area1: Ptr<u8>, area2: Ptr<u8>, src_offset: i32, dest_offset: i32, length: i32) {
    for i in 0..AREA_SIZE {
        *area1.offset(i as isize).m() = (i & 0xFF) as u8;
        *area2.offset(i as isize).m() = (i & 0xFF) as u8;
    }
    mem_move(area1.offset(dest_offset as isize).cast(), area1.offset(src_offset as isize).cast(), length as usize);
    rt::memmove(
        area2.offset(dest_offset as isize).cast::<rt::c_void>(),
        area2.offset(src_offset as isize).cast::<rt::c_void>(),
        length as usize,
    );
    if rt::memcmp(area1.cast::<rt::c_void>(), area2.cast::<rt::c_void>(), AREA_SIZE as usize) != 0 {
        rt::printf(
            c"MemMove(): src_offset: %d, dest_offset: %d, length: %d\n".p(),
            rt::va!(src_offset, dest_offset, length),
        );
        for i in 0..AREA_SIZE {
            if *area1.offset(i as isize) == *area2.offset(i as isize) {
                continue;
            }
            rt::printf(
                c"diff at offset %d (%p): is %d, should be %d\n".p(),
                rt::va!(
                    i,
                    area1.offset(i as isize).cast::<rt::c_void>(),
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

rt::derives!(UtilsTestUtils1Test, base: Test);

impl UtilsTestUtils1Test {
    pub unsafe fn test_body(&self) {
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
        check_eq!(-2i32, -8 >> 2, c"-2 == -8 >> 2");
        check_eq!(-2i32, -8 >> 2, c"-2 == static_cast<int8_t>(-8) >> 2");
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

pub static UTILS_TEST_UTILS1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_utils1_test_test_info() {
    *UTILS_TEST_UTILS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utils1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    256,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                256,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestUtils1Test>(
                    TestFactoryImpl::<UtilsTestUtils1Test>::new_utils_test_utils1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestUtils1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_UTILS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestUtils1TestVtable {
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
pub struct UtilsTestBitSetComputerTest {
    pub base: Test,
}

rt::derives!(UtilsTestBitSetComputerTest, base: Test);

impl UtilsTestBitSetComputerTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(mut buffer = UniqueArray::<u8>::make((offset + words) as usize));
        for i in 0..words {
            let index =
                BitSetComputer::<u8, 2, 8, u8>::index::<{ BitSetComputer::<u8, 2, 8, u8>::ITEMS_PER_WORD }>(offset, i);
            let mut data = *buffer.index(index as usize);
            data = BitSetComputer::<u8, 2, 8, u8>::encode(data, i, (i % 4) as u8);
            *buffer.index(index as usize).m() = data;
        }
        for i in 0..words {
            let index =
                BitSetComputer::<u8, 2, 8, u8>::index::<{ BitSetComputer::<u8, 2, 8, u8>::ITEMS_PER_WORD }>(offset, i);
            let mut data = *buffer.index(index as usize);
            let _cmp = cmp_eq_impl_i32(i % 4, BitSetComputer::<u8, 2, 8, u8>::decode(data, i));
            rt::check!(_cmp, v8_fatal, c"i % 4 == TwoBits::decode(data, i)");
        }
    }
}

pub static UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_bit_set_computer_test_test_info() {
    *UTILS_TEST_BIT_SET_COMPUTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitSetComputer".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    293,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                293,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                293,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestBitSetComputerTest>(
                    TestFactoryImpl::<UtilsTestBitSetComputerTest>::new_utils_test_bit_set_computer_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestBitSetComputerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_BIT_SET_COMPUTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestBitSetComputerTestVtable {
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
pub struct UtilsTestSNPrintFTest {
    pub base: Test,
}

rt::derives!(UtilsTestSNPrintFTest, base: Test);

impl UtilsTestSNPrintFTest {
    pub unsafe fn test_body(&self) {
        // Make sure that strings that are truncated because of too small
        // buffers are zero-terminated anyway.
        let s = c"the quick lazy .... oh forget it!".p();
        let length = rt::strlen(s) as i32;
        for i in 1..length.wrapping_mul(2) {
            rt::object!(mut buffer = UniqueArray::<i8>::new_for_overwrite((i + 1) as usize));
            *buffer.index(i as usize).m() = TEST_BODY_MARKER;
            let n = snprintf(span::from_value(Vector::with_data(buffer.begin(), i as usize)), c"%s".p(), rt::va!(s));
            check!(n <= i, c"n <= i");
            check!(n == length || n == -1, c"n == length || n == -1");
            check_eq!(
                0,
                strncmp(buffer.begin().raw(), s.raw(), (i - 1) as usize),
                c"0 == strncmp(buffer.begin(), s, i - 1)"
            );
            let _cmp = TEST_BODY_MARKER == *buffer.index(i as usize);
            rt::check!(_cmp, v8_fatal, c"kMarker == buffer[i]");
            if i <= length {
                check_eq_2!(i - 1, rt::strlen(buffer.begin()), c"i - 1 == strlen(buffer.begin())");
            } else {
                check_eq_2!(length, rt::strlen(buffer.begin()), c"length == strlen(buffer.begin())");
            }
        }
    }
}

pub static UTILS_TEST_SNPRINTF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_snprintf_test_test_info() {
    *UTILS_TEST_SNPRINTF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SNPrintF".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    335,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                335,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                335,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestSNPrintFTest>(TestFactoryImpl::<
                    UtilsTestSNPrintFTest,
                >::new_utils_test_snprintf_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_MARKER: i8 = 42;

impl UtilsTestSNPrintFTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SNPRINTF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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

pub static UTILS_TEST_SNPRINTF_TEST_VTABLE: rt::Const<(rt::VTable<UtilsTestSNPrintFTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UtilsTestSNPrintFTestVtable {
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
pub struct UtilsTestMemMoveTest {
    pub base: Test,
}

rt::derives!(UtilsTestMemMoveTest, base: Test);

impl UtilsTestMemMoveTest {
    pub unsafe fn test_body(&self) {
        let area1 = rt::operator_new_array(AREA_SIZE as usize * size_of::<u8>()).cast::<u8>();
        let area2 = rt::operator_new_array(AREA_SIZE as usize * size_of::<u8>()).cast::<u8>();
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
            rt::operator_delete_array(area1.cast::<rt::c_void>());
        }
        if !area2.is_null() {
            rt::operator_delete_array(area2.cast::<rt::c_void>());
        }
    }
}

pub static UTILS_TEST_MEM_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_mem_move_test_test_info() {
    *UTILS_TEST_MEM_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MemMove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    358,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                358,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestMemMoveTest>(
                    TestFactoryImpl::<UtilsTestMemMoveTest>::new_utils_test_mem_move_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const MIN_OFFSET: i32 = 32;

pub const MAX_OFFSET: i32 = 64;

pub const MAX_LENGTH: i32 = 128;

impl UtilsTestMemMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_MEM_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestMemMoveTestVtable {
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
pub struct UtilsTestCollectorTest {
    pub base: Test,
}

rt::derives!(UtilsTestCollectorTest, base: Test);

impl UtilsTestCollectorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(Collector<i32>, collector = Collector::<i32>::new(8));
        let loops: i32 = 5;
        let sequential_size: i32 = 1000;
        let block_size: i32 = 7;
        for _ in 0..loops {
            let block = collector.add_block_i32(7, 0xBADCAFE);
            for i in 0..sequential_size {
                collector.add(i);
            }
            for i in 0..block_size - 1 {
                *block.index(i as usize).m() = i * 7;
            }
        }
        rt::object!(UniqueArray<i32>, mut result = collector.to_vector());
        check_eq_2!(
            loops * (block_size + sequential_size),
            result.size(),
            c"kLoops * (kBlockSize + kSequentialSize) == result.size()"
        );
        for i in 0..loops {
            let offset = i * (sequential_size + block_size);
            for j in 0..block_size - 1 {
                check_eq!(j * 7, *result.index((offset + j) as usize), c"j * 7 == result[offset + j]");
            }
            check_eq!(
                0xBADCAFE,
                *result.index((offset + block_size - 1) as usize),
                c"0xBADCAFE == result[offset + kBlockSize - 1]"
            );
            for j in 0..sequential_size {
                check_eq!(
                    j,
                    *result.index((offset + block_size + j) as usize),
                    c"j == result[offset + kBlockSize + j]"
                );
            }
        }
    }
}

pub static UTILS_TEST_COLLECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_collector_test_test_info() {
    *UTILS_TEST_COLLECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collector".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    378,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                378,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestCollectorTest>(TestFactoryImpl::<
                    UtilsTestCollectorTest,
                >::new_utils_test_collector_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestCollectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_COLLECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestCollectorTestVtable {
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
pub struct UtilsTestSequenceCollectorTest {
    pub base: Test,
}

rt::derives!(UtilsTestSequenceCollectorTest, base: Test);

impl UtilsTestSequenceCollectorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SequenceCollector<i32>, collector = SequenceCollector::<i32>::new(8));
        let loops: i32 = 5000;
        let max_sequence_size: i32 = 13;
        let mut total_length: usize = 0;
        for loop_ in 0..loops {
            let seq_length = loop_ % max_sequence_size;
            collector.start_sequence();
            for j in 0..seq_length {
                collector.add(j);
            }
            let sequence = collector.end_sequence();
            for j in 0..seq_length {
                check_eq!(j, *sequence.index(j as usize), c"j == sequence[j]");
            }
            total_length = total_length.wrapping_add(seq_length as usize);
        }
        rt::object!(UniqueArray<i32>, mut result = collector.to_vector());
        check_eq!(total_length, result.size(), c"total_length == result.size()");
        let mut offset: i32 = 0;
        for loop_ in 0..loops {
            let seq_length = loop_ % max_sequence_size;
            for j in 0..seq_length {
                check_eq!(j, *result.index(offset as usize), c"j == result[offset]");
                offset = offset.wrapping_add(1);
            }
        }
    }
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_sequence_collector_test_test_info() {
    *UTILS_TEST_SEQUENCE_COLLECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SequenceCollector".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    406,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                406,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                406,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestSequenceCollectorTest>(
                    TestFactoryImpl::<UtilsTestSequenceCollectorTest>::new_utils_test_sequence_collector_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UtilsTestSequenceCollectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SEQUENCE_COLLECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: UtilsTestSequenceCollectorTestVtable {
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
pub struct UtilsTestSequenceCollectorRegressionTest {
    pub base: Test,
}

rt::derives!(UtilsTestSequenceCollectorRegressionTest, base: Test);

impl UtilsTestSequenceCollectorRegressionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SequenceCollector<i8>, collector = SequenceCollector::<i8>::new(16));
        collector.start_sequence();
        collector.add(b'0' as i8);
        collector.add_block(Vector::with_data(c"12345678901234567890123456789012".p(), 32));
        let seq = collector.end_sequence();
        check_eq!(
            0,
            strncmp(c"0123456789012345678901234567890123".as_ptr(), seq.begin().raw(), seq.length() as usize),
            c"0 == strncmp(\"0123456789012345678901234567890123\", seq.begin(), seq.length())"
        );
    }
}

pub static UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_sequence_collector_regression_test_test_info() {
    *UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SequenceCollectorRegression".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 435)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/utils-unittest.cc".p(), 435), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/utils-unittest.cc".p(), 435), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUtilsTestSequenceCollectorRegressionTest>(TestFactoryImpl::<UtilsTestSequenceCollectorRegressionTest>::new_utils_test_sequence_collector_regression_test())).0).release().cast())
    };
}

impl UtilsTestSequenceCollectorRegressionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_SEQUENCE_COLLECTOR_REGRESSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: UtilsTestSequenceCollectorRegressionTestVtable {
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
pub struct UtilsTestCPlusPlus11FeaturesTest {
    pub base: Test,
}

rt::derives!(UtilsTestCPlusPlus11FeaturesTest, base: Test);

impl UtilsTestCPlusPlus11FeaturesTest {
    pub unsafe fn test_body(&self) {
        let s = TestBodyS { x: true, t: ST { y: 3.1415, z: [1, 2, 3] } };
        check_eq!(2, s.t.z[1], c"2 == s.t.z[1]");
        rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(initializer_list::<i32>::of(&[11, 22, 33, 44])));
        vec.push_back_move(55);
        vec.push_back_move(66);
        for i in rt::each(vec.begin_mut().__i, vec.end_mut().__i) {
            *i.m() = (*i).wrapping_add(1);
        }
        let mut j: i32 = 12;
        for i in rt::values(vec.begin_mut().__i, vec.end_mut().__i) {
            check_eq!(j, i, c"j == i");
            j = j.wrapping_add(11);
        }
    }
}

pub static UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_utils_test_c_plus_plus11_features_test_test_info() {
    *UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UtilsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CPlusPlus11Features".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    446,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                446,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/utils-unittest.cc".p(),
                446,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUtilsTestCPlusPlus11FeaturesTest>(
                    TestFactoryImpl::<UtilsTestCPlusPlus11FeaturesTest>::new_utils_test_c_plus_plus11_features_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UTILS_TEST_C_PLUS_PLUS11_FEATURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: UtilsTestCPlusPlus11FeaturesTestVtable {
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
