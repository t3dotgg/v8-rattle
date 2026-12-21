// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrTurboshaftTypesTestFloat32LeastUpperBoundTest, UniquePtrTurboshaftTypesTestFloat32Test,
    UniquePtrTurboshaftTypesTestFloat64LeastUpperBoundTest, UniquePtrTurboshaftTypesTestFloat64Test,
    UniquePtrTurboshaftTypesTestWord32LeastUpperBoundTest, UniquePtrTurboshaftTypesTestWord32Test,
    UniquePtrTurboshaftTypesTestWord64LeastUpperBoundTest, UniquePtrTurboshaftTypesTestWord64Test,
    UniquePtrTurboshaftTypesTestWordIntersectWrappingRangesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::turboshaft::types::{
    Float32Type, Float64Type, FloatTypeSpecial, MAX_SET_SIZE, ResolutionMode, Word32Type, Word64Type,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_turboshaft_types_test;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(TurboshaftTypesTest, base: TestWithNativeContextAndZone);

impl TurboshaftTypesTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestVtable {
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
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32Test {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestWord32Test, base: TurboshaftTypesTest);

impl TurboshaftTypesTestWord32Test {
    pub unsafe fn test_body(&self) {
        let max_value: u32 = u32::MAX;
        // Complete range
        {
            let t = Word32Type::any();
            expect_true!(
                Word32Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(0).IsSubtypeOf(t)",
                25
            );
            expect_true!(
                Word32Type::constant(800).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(800).IsSubtypeOf(t)",
                26
            );
            expect_true!(
                Word32Type::constant(max_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(max_value).IsSubtypeOf(t)",
                27
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({0, 1}, zone()).IsSubtypeOf(t)",
                28
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::of(&[0, max_value]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)",
                29
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::of(&[3, 9, max_value.wrapping_sub(1)]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)",
                30
            );
            expect_true!(
                Word32Type::range_with_from(0, 10, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(0, 10, zone()).IsSubtypeOf(t)",
                31
            );
            expect_true!(
                Word32Type::range_with_from(800, 1200, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(800, 1200, zone()).IsSubtypeOf(t)",
                32
            );
            expect_true!(
                Word32Type::range_with_from(1, max_value.wrapping_sub(1), self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)",
                33
            );
            expect_true!(
                Word32Type::range_with_from(0, max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(0, max_value, zone()).IsSubtypeOf(t)",
                34
            );
            expect_true!(
                Word32Type::range_with_from(max_value.wrapping_sub(20), 20, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)",
                35
            );
            expect_true!(
                Word32Type::range_with_from(1000, 999, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(1000, 999, zone()).IsSubtypeOf(t)",
                36
            );
            expect_true!(
                Word32Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Any().IsSubtypeOf(t)",
                37
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                38
            );
        }
        // Range (non-wrapping)
        {
            let t = Word32Type::range_with_from(100, 300, self.zone());
            expect_true!(
                !Word32Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(0).IsSubtypeOf(t)",
                44
            );
            expect_true!(
                !Word32Type::constant(99).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(99).IsSubtypeOf(t)",
                45
            );
            expect_true!(
                Word32Type::constant(100).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(100).IsSubtypeOf(t)",
                46
            );
            expect_true!(
                Word32Type::constant(250).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(250).IsSubtypeOf(t)",
                47
            );
            expect_true!(
                Word32Type::constant(300).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(300).IsSubtypeOf(t)",
                48
            );
            expect_true!(
                !Word32Type::constant(301).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(301).IsSubtypeOf(t)",
                49
            );
            expect_true!(
                !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 150]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({0, 150}, zone()).IsSubtypeOf(t)",
                50
            );
            expect_true!(
                !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[99, 100]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({99, 100}, zone()).IsSubtypeOf(t)",
                51
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[100, 105]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({100, 105}, zone()).IsSubtypeOf(t)",
                52
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[150, 200, 250]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)",
                53
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[150, 300]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({150, 300}, zone()).IsSubtypeOf(t)",
                54
            );
            expect_true!(
                !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[300, 301]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({300, 301}, zone()).IsSubtypeOf(t)",
                55
            );
            expect_true!(
                !Word32Type::range_with_from(50, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(50, 150, zone()).IsSubtypeOf(t)",
                56
            );
            expect_true!(
                !Word32Type::range_with_from(99, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(99, 150, zone()).IsSubtypeOf(t)",
                57
            );
            expect_true!(
                Word32Type::range_with_from(100, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(100, 150, zone()).IsSubtypeOf(t)",
                58
            );
            expect_true!(
                Word32Type::range_with_from(150, 250, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(150, 250, zone()).IsSubtypeOf(t)",
                59
            );
            expect_true!(
                Word32Type::range_with_from(250, 300, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(250, 300, zone()).IsSubtypeOf(t)",
                60
            );
            expect_true!(
                !Word32Type::range_with_from(250, 301, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(250, 301, zone()).IsSubtypeOf(t)",
                61
            );
            expect_true!(
                !Word32Type::range_with_from(99, 301, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(99, 301, zone()).IsSubtypeOf(t)",
                62
            );
            expect_true!(
                !Word32Type::range_with_from(800, 9000, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(800, 9000, zone()).IsSubtypeOf(t)",
                63
            );
            expect_true!(
                !Word32Type::range_with_from(max_value.wrapping_sub(100), 100, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)",
                65
            );
            expect_true!(
                !Word32Type::range_with_from(250, 200, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(250, 200, zone()).IsSubtypeOf(t)",
                66
            );
            expect_true!(
                !Word32Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Any().IsSubtypeOf(t)",
                67
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                68
            );
        }
        // Range (wrapping)
        {
            let large_value = max_value.wrapping_sub(1000);
            let t = Word32Type::range_with_from(large_value, 800, self.zone());
            expect_true!(
                Word32Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(0).IsSubtypeOf(t)",
                75
            );
            expect_true!(
                Word32Type::constant(800).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(800).IsSubtypeOf(t)",
                76
            );
            expect_true!(
                !Word32Type::constant(801).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(801).IsSubtypeOf(t)",
                77
            );
            expect_true!(
                !Word32Type::constant(5000).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(5000).IsSubtypeOf(t)",
                78
            );
            expect_true!(
                !Word32Type::constant(large_value.wrapping_sub(1)).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Constant(large_value - 1).IsSubtypeOf(t)",
                79
            );
            expect_true!(
                Word32Type::constant(large_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(large_value).IsSubtypeOf(t)",
                80
            );
            expect_true!(
                Word32Type::constant(large_value.wrapping_add(5)).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(large_value + 5).IsSubtypeOf(t)",
                81
            );
            expect_true!(
                Word32Type::constant(max_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Constant(max_value).IsSubtypeOf(t)",
                82
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 800]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({0, 800}, zone()).IsSubtypeOf(t)",
                83
            );
            expect_true!(
                !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 801]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({0, 801}, zone()).IsSubtypeOf(t)",
                84
            );
            expect_true!(
                !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 600, 900]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)",
                85
            );
            expect_true!(
                Word32Type::set_initializer_list(initializer_list::of(&[0, max_value]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)",
                86
            );
            expect_true!(
                Word32Type::set_initializer_list(
                    initializer_list::of(&[100, max_value.wrapping_sub(100)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)",
                87
            );
            expect_true!(
                !Word32Type::set_initializer_list(
                    initializer_list::of(&[large_value.wrapping_sub(1), large_value.wrapping_add(5)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)",
                89
            );
            expect_true!(
                Word32Type::set_initializer_list(
                    initializer_list::of(&[large_value, large_value.wrapping_add(5), max_value.wrapping_sub(5)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)",
                92
            );
            expect_true!(
                Word32Type::range_with_from(0, 800, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(0, 800, zone()).IsSubtypeOf(t)",
                93
            );
            expect_true!(
                Word32Type::range_with_from(100, 300, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(100, 300, zone()).IsSubtypeOf(t)",
                94
            );
            expect_true!(
                !Word32Type::range_with_from(0, 801, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(0, 801, zone()).IsSubtypeOf(t)",
                95
            );
            expect_true!(
                !Word32Type::range_with_from(200, max_value.wrapping_sub(200), self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)",
                97
            );
            expect_true!(
                !Word32Type::range_with_from(large_value.wrapping_sub(1), max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)",
                99
            );
            expect_true!(
                Word32Type::range_with_from(large_value, max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)",
                101
            );
            expect_true!(
                Word32Type::range_with_from(large_value.wrapping_add(100), max_value.wrapping_sub(100), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)",
                103
            );
            expect_true!(
                Word32Type::range_with_from(large_value, 800, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(large_value, 800, zone()).IsSubtypeOf(t)",
                104
            );
            expect_true!(
                Word32Type::range_with_from(large_value.wrapping_add(100), 700, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word32Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)",
                106
            );
            expect_true!(
                !Word32Type::range_with_from(large_value.wrapping_sub(1), 799, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)",
                108
            );
            expect_true!(
                !Word32Type::range_with_from(large_value.wrapping_add(1), 801, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)",
                110
            );
            expect_true!(
                !Word32Type::range_with_from(5000, 100, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Range(5000, 100, zone()).IsSubtypeOf(t)",
                111
            );
            expect_true!(
                !Word32Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word32Type::Any().IsSubtypeOf(t)",
                112
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                113
            );
        }
        // Set
        let _cmp = MAX_SET_SIZE > 2;
        rt::check!(_cmp, v8_fatal, c"Word32Type::kMaxSetSize > 2");
        let t = Word32Type::set_initializer_list(initializer_list::<u32>::of(&[4, 890]), self.zone());
        expect_true!(
            !Word32Type::constant(0).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Constant(0).IsSubtypeOf(t)",
            120
        );
        expect_true!(
            !Word32Type::constant(3).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Constant(3).IsSubtypeOf(t)",
            121
        );
        expect_true!(
            Word32Type::constant(4).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word32Type::Constant(4).IsSubtypeOf(t)",
            122
        );
        expect_true!(
            !Word32Type::constant(5).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Constant(5).IsSubtypeOf(t)",
            123
        );
        expect_true!(
            !Word32Type::constant(889).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Constant(889).IsSubtypeOf(t)",
            124
        );
        expect_true!(
            Word32Type::constant(890).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word32Type::Constant(890).IsSubtypeOf(t)",
            125
        );
        expect_true!(
            !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 4]), self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Set({0, 4}, zone()).IsSubtypeOf(t)",
            126
        );
        expect_true!(
            !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[4, 90]), self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Set({4, 90}, zone()).IsSubtypeOf(t)",
            127
        );
        expect_true!(
            Word32Type::set_initializer_list(initializer_list::<u32>::of(&[4, 890]), self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word32Type::Set({4, 890}, zone()).IsSubtypeOf(t)",
            128
        );
        expect_true!(
            !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 4, 890]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)",
            129
        );
        expect_true!(
            !Word32Type::set_initializer_list(initializer_list::<u32>::of(&[4, 890, 1000]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)",
            130
        );
        expect_true!(
            !Word32Type::set_initializer_list(initializer_list::of(&[890, max_value]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Set({890, max_value}, zone()).IsSubtypeOf(t)",
            131
        );
        expect_true!(
            !Word32Type::range_with_from(0, 100, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(0, 100, zone()).IsSubtypeOf(t)",
            132
        );
        expect_true!(
            !Word32Type::range_with_from(4, 890, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(4, 890, zone()).IsSubtypeOf(t)",
            133
        );
        expect_true!(
            !Word32Type::range_with_from(800, 900, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(800, 900, zone()).IsSubtypeOf(t)",
            134
        );
        expect_true!(
            !Word32Type::range_with_from(800, 100, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(800, 100, zone()).IsSubtypeOf(t)",
            135
        );
        expect_true!(
            !Word32Type::range_with_from(890, 4, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(890, 4, zone()).IsSubtypeOf(t)",
            136
        );
        expect_true!(
            !Word32Type::range_with_from(max_value.wrapping_sub(5), 4, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)",
            137
        );
        expect_true!(
            !Word32Type::any().is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Any().IsSubtypeOf(t)",
            138
        );
        expect_true_2!(
            t.is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"t.IsSubtypeOf(t)",
            139
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Word32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                19,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord32Test>(
                    TestFactoryImpl::<TurboshaftTypesTestWord32Test>::new_turboshaft_types_test_word32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TurboshaftTypesTestWord32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_WORD32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestWord32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestWord32TestVtable {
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
pub struct TurboshaftTypesTestWord64Test {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestWord64Test, base: TurboshaftTypesTest);

impl TurboshaftTypesTestWord64Test {
    pub unsafe fn test_body(&self) {
        let max_value: usize = usize::MAX;
        // Complete range
        {
            let t = Word64Type::any();
            expect_true!(
                Word64Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(0).IsSubtypeOf(t)",
                149
            );
            expect_true!(
                Word64Type::constant(800).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(800).IsSubtypeOf(t)",
                150
            );
            expect_true!(
                Word64Type::constant(max_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(max_value).IsSubtypeOf(t)",
                151
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 1]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({0, 1}, zone()).IsSubtypeOf(t)",
                152
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::of(&[0, max_value]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)",
                153
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::of(&[3, 9, max_value.wrapping_sub(1)]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)",
                154
            );
            expect_true!(
                Word64Type::range_with_from(0, 10, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(0, 10, zone()).IsSubtypeOf(t)",
                155
            );
            expect_true!(
                Word64Type::range_with_from(800, 1200, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(800, 1200, zone()).IsSubtypeOf(t)",
                156
            );
            expect_true!(
                Word64Type::range_with_from(1, max_value.wrapping_sub(1), self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)",
                157
            );
            expect_true!(
                Word64Type::range_with_from(0, max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(0, max_value, zone()).IsSubtypeOf(t)",
                158
            );
            expect_true!(
                Word64Type::range_with_from(max_value.wrapping_sub(20), 20, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)",
                159
            );
            expect_true!(
                Word64Type::range_with_from(1000, 999, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(1000, 999, zone()).IsSubtypeOf(t)",
                160
            );
            expect_true!(
                Word64Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Any().IsSubtypeOf(t)",
                161
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                162
            );
        }
        // Range (non-wrapping)
        {
            let t = Word64Type::range_with_from(100, 300, self.zone());
            expect_true!(
                !Word64Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(0).IsSubtypeOf(t)",
                168
            );
            expect_true!(
                !Word64Type::constant(99).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(99).IsSubtypeOf(t)",
                169
            );
            expect_true!(
                Word64Type::constant(100).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(100).IsSubtypeOf(t)",
                170
            );
            expect_true!(
                Word64Type::constant(250).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(250).IsSubtypeOf(t)",
                171
            );
            expect_true!(
                Word64Type::constant(300).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(300).IsSubtypeOf(t)",
                172
            );
            expect_true!(
                !Word64Type::constant(301).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(301).IsSubtypeOf(t)",
                173
            );
            expect_true!(
                !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 150]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({0, 150}, zone()).IsSubtypeOf(t)",
                174
            );
            expect_true!(
                !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[99, 100]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({99, 100}, zone()).IsSubtypeOf(t)",
                175
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::<usize>::of(&[100, 105]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({100, 105}, zone()).IsSubtypeOf(t)",
                176
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::<usize>::of(&[150, 200, 250]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)",
                177
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::<usize>::of(&[150, 300]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({150, 300}, zone()).IsSubtypeOf(t)",
                178
            );
            expect_true!(
                !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[300, 301]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({300, 301}, zone()).IsSubtypeOf(t)",
                179
            );
            expect_true!(
                !Word64Type::range_with_from(50, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(50, 150, zone()).IsSubtypeOf(t)",
                180
            );
            expect_true!(
                !Word64Type::range_with_from(99, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(99, 150, zone()).IsSubtypeOf(t)",
                181
            );
            expect_true!(
                Word64Type::range_with_from(100, 150, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(100, 150, zone()).IsSubtypeOf(t)",
                182
            );
            expect_true!(
                Word64Type::range_with_from(150, 250, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(150, 250, zone()).IsSubtypeOf(t)",
                183
            );
            expect_true!(
                Word64Type::range_with_from(250, 300, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(250, 300, zone()).IsSubtypeOf(t)",
                184
            );
            expect_true!(
                !Word64Type::range_with_from(250, 301, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(250, 301, zone()).IsSubtypeOf(t)",
                185
            );
            expect_true!(
                !Word64Type::range_with_from(99, 301, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(99, 301, zone()).IsSubtypeOf(t)",
                186
            );
            expect_true!(
                !Word64Type::range_with_from(800, 9000, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(800, 9000, zone()).IsSubtypeOf(t)",
                187
            );
            expect_true!(
                !Word64Type::range_with_from(max_value.wrapping_sub(100), 100, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)",
                189
            );
            expect_true!(
                !Word64Type::range_with_from(250, 200, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(250, 200, zone()).IsSubtypeOf(t)",
                190
            );
            expect_true!(
                !Word64Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Any().IsSubtypeOf(t)",
                191
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                192
            );
        }
        // Range (wrapping)
        {
            let large_value = max_value.wrapping_sub(1000);
            let t = Word64Type::range_with_from(large_value, 800, self.zone());
            expect_true!(
                Word64Type::constant(0).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(0).IsSubtypeOf(t)",
                199
            );
            expect_true!(
                Word64Type::constant(800).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(800).IsSubtypeOf(t)",
                200
            );
            expect_true!(
                !Word64Type::constant(801).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(801).IsSubtypeOf(t)",
                201
            );
            expect_true!(
                !Word64Type::constant(5000).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(5000).IsSubtypeOf(t)",
                202
            );
            expect_true!(
                !Word64Type::constant(large_value.wrapping_sub(1)).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Constant(large_value - 1).IsSubtypeOf(t)",
                203
            );
            expect_true!(
                Word64Type::constant(large_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(large_value).IsSubtypeOf(t)",
                204
            );
            expect_true!(
                Word64Type::constant(large_value.wrapping_add(5)).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(large_value + 5).IsSubtypeOf(t)",
                205
            );
            expect_true!(
                Word64Type::constant(max_value).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Constant(max_value).IsSubtypeOf(t)",
                206
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 800]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({0, 800}, zone()).IsSubtypeOf(t)",
                207
            );
            expect_true!(
                !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 801]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({0, 801}, zone()).IsSubtypeOf(t)",
                208
            );
            expect_true!(
                !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 600, 900]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)",
                209
            );
            expect_true!(
                Word64Type::set_initializer_list(initializer_list::of(&[0, max_value]), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)",
                210
            );
            expect_true!(
                Word64Type::set_initializer_list(
                    initializer_list::of(&[100, max_value.wrapping_sub(100)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)",
                211
            );
            expect_true!(
                !Word64Type::set_initializer_list(
                    initializer_list::of(&[large_value.wrapping_sub(1), large_value.wrapping_add(5)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)",
                213
            );
            expect_true!(
                Word64Type::set_initializer_list(
                    initializer_list::of(&[large_value, large_value.wrapping_add(5), max_value.wrapping_sub(5)]),
                    self.zone()
                )
                .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)",
                216
            );
            expect_true!(
                Word64Type::range_with_from(0, 800, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(0, 800, zone()).IsSubtypeOf(t)",
                217
            );
            expect_true!(
                Word64Type::range_with_from(100, 300, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(100, 300, zone()).IsSubtypeOf(t)",
                218
            );
            expect_true!(
                !Word64Type::range_with_from(0, 801, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(0, 801, zone()).IsSubtypeOf(t)",
                219
            );
            expect_true!(
                !Word64Type::range_with_from(200, max_value.wrapping_sub(200), self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)",
                221
            );
            expect_true!(
                !Word64Type::range_with_from(large_value.wrapping_sub(1), max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)",
                223
            );
            expect_true!(
                Word64Type::range_with_from(large_value, max_value, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)",
                225
            );
            expect_true!(
                Word64Type::range_with_from(large_value.wrapping_add(100), max_value.wrapping_sub(100), self.zone())
                    .is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)",
                227
            );
            expect_true!(
                Word64Type::range_with_from(large_value, 800, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(large_value, 800, zone()).IsSubtypeOf(t)",
                228
            );
            expect_true!(
                Word64Type::range_with_from(large_value.wrapping_add(100), 700, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"Word64Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)",
                230
            );
            expect_true!(
                !Word64Type::range_with_from(large_value.wrapping_sub(1), 799, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)",
                232
            );
            expect_true!(
                !Word64Type::range_with_from(large_value.wrapping_add(1), 801, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)",
                234
            );
            expect_true!(
                !Word64Type::range_with_from(5000, 100, self.zone()).is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Range(5000, 100, zone()).IsSubtypeOf(t)",
                235
            );
            expect_true!(
                !Word64Type::any().is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"!Word64Type::Any().IsSubtypeOf(t)",
                236
            );
            expect_true_2!(
                t.is_subtype_of(t.p()),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"t.IsSubtypeOf(t)",
                237
            );
        }
        // Set
        let _cmp = MAX_SET_SIZE > 2;
        rt::check!(_cmp, v8_fatal, c"Word64Type::kMaxSetSize > 2");
        let t = Word64Type::set_initializer_list(initializer_list::<usize>::of(&[4, 890]), self.zone());
        expect_true!(
            !Word64Type::constant(0).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Constant(0).IsSubtypeOf(t)",
            244
        );
        expect_true!(
            !Word64Type::constant(3).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Constant(3).IsSubtypeOf(t)",
            245
        );
        expect_true!(
            Word64Type::constant(4).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word64Type::Constant(4).IsSubtypeOf(t)",
            246
        );
        expect_true!(
            !Word64Type::constant(5).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Constant(5).IsSubtypeOf(t)",
            247
        );
        expect_true!(
            !Word64Type::constant(889).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Constant(889).IsSubtypeOf(t)",
            248
        );
        expect_true!(
            Word64Type::constant(890).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word64Type::Constant(890).IsSubtypeOf(t)",
            249
        );
        expect_true!(
            !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 4]), self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Set({0, 4}, zone()).IsSubtypeOf(t)",
            250
        );
        expect_true!(
            !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[4, 90]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Set({4, 90}, zone()).IsSubtypeOf(t)",
            251
        );
        expect_true!(
            Word64Type::set_initializer_list(initializer_list::<usize>::of(&[4, 890]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word64Type::Set({4, 890}, zone()).IsSubtypeOf(t)",
            252
        );
        expect_true!(
            !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 4, 890]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)",
            253
        );
        expect_true!(
            !Word64Type::set_initializer_list(initializer_list::<usize>::of(&[4, 890, 1000]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)",
            254
        );
        expect_true!(
            !Word64Type::set_initializer_list(initializer_list::of(&[890, max_value]), self.zone())
                .is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Set({890, max_value}, zone()).IsSubtypeOf(t)",
            255
        );
        expect_true!(
            !Word64Type::range_with_from(0, 100, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(0, 100, zone()).IsSubtypeOf(t)",
            256
        );
        expect_true!(
            !Word64Type::range_with_from(4, 890, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(4, 890, zone()).IsSubtypeOf(t)",
            257
        );
        expect_true!(
            !Word64Type::range_with_from(800, 900, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(800, 900, zone()).IsSubtypeOf(t)",
            258
        );
        expect_true!(
            !Word64Type::range_with_from(800, 100, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(800, 100, zone()).IsSubtypeOf(t)",
            259
        );
        expect_true!(
            !Word64Type::range_with_from(890, 4, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(890, 4, zone()).IsSubtypeOf(t)",
            260
        );
        expect_true!(
            !Word64Type::range_with_from(max_value.wrapping_sub(5), 4, self.zone()).is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)",
            261
        );
        expect_true!(
            !Word64Type::any().is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word64Type::Any().IsSubtypeOf(t)",
            262
        );
        expect_true_2!(
            t.is_subtype_of(t.p()),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"t.IsSubtypeOf(t)",
            263
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word64_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Word64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    143,
                ))
                .0,
            ),
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                143,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                143,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord64Test>(
                    TestFactoryImpl::<TurboshaftTypesTestWord64Test>::new_turboshaft_types_test_word64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TurboshaftTypesTestWord64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_WORD64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestWord64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestWord64TestVtable {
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
pub struct TurboshaftTypesTestFloat32Test {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestFloat32Test, base: TurboshaftTypesTest);

impl TurboshaftTypesTestFloat32Test {
    pub unsafe fn test_body(&self) {
        let large_value: f32 = f32::MAX * 0.99;
        let inf: f32 = f32::INFINITY;
        let nan = FloatTypeSpecial::NaN;
        let minus_zero = FloatTypeSpecial::MinusZero;
        let no_special_values = FloatTypeSpecial::NoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_3 = rt::room!([bool; 2]);
            *t_3.p().cast::<bool>().m() = false;
            *t_3.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_3.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::any(nan as u32 | minus_zero as u32);
                expect_true!(
                    Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::NaN().IsSubtypeOf(t)",
                    279
                );
                expect_true!(
                    Float32Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(0.0f).IsSubtypeOf(t)",
                    280
                );
                expect_true!(
                    Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::MinusZero().IsSubtypeOf(t)",
                    281
                );
                expect_true!(
                    Float32Type::constant(391.113).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(391.113f).IsSubtypeOf(t)",
                    282
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::<f32>::of(&[0.13, 91.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)",
                    283
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::of(&[-100.4, large_value]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)",
                    285
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::of(&[-inf, inf]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)",
                    286
                );
                expect_true!(
                    Float32Type::range_with_min_u32(0.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)",
                    287
                );
                expect_true!(
                    Float32Type::range_with_min_u32(-inf, 12.3, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)",
                    288
                );
                expect_true!(
                    Float32Type::range_with_min_u32(-inf, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)",
                    289
                );
                expect_true!(
                    Float32Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Any(sv).IsSubtypeOf(t)",
                    290
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    291
                );
            }
        }
        // Complete range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::any(minus_zero as u32);
                expect_true!(
                    !Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::NaN().IsSubtypeOf(t)",
                    298
                );
                expect_true!(
                    Float32Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(0.0f).IsSubtypeOf(t)",
                    299
                );
                expect_true!(
                    Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::MinusZero().IsSubtypeOf(t)",
                    300
                );
                expect_true!(
                    Float32Type::constant(391.113).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(391.113f).IsSubtypeOf(t)",
                    301
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(
                            initializer_list::<f32>::of(&[0.13, 91.0]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    303
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(
                            initializer_list::of(&[-100.4, large_value]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    306
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(initializer_list::of(&[-inf, inf]), sv, self.zone())
                            .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    308
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::range_with_min_u32(0.0, inf, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    310
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::range_with_min_u32(-inf, 12.3, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    312
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::range_with_min_u32(-inf, inf, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    314
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::any(sv).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Any(sv).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    315
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    316
                );
            }
        }
        // Range (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::range_with_min_u32(-1.0, 3.14159, nan as u32 | minus_zero as u32, self.zone());
                expect_true!(
                    Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::NaN().IsSubtypeOf(t)",
                    324
                );
                expect_true!(
                    !Float32Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)",
                    325
                );
                expect_true!(
                    !Float32Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)",
                    326
                );
                expect_true!(
                    Float32Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)",
                    327
                );
                expect_true!(
                    Float32Type::constant(-0.99).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)",
                    328
                );
                expect_true!(
                    Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::MinusZero().IsSubtypeOf(t)",
                    329
                );
                expect_true!(
                    Float32Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(0.0f).IsSubtypeOf(t)",
                    330
                );
                expect_true!(
                    Float32Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)",
                    331
                );
                expect_true!(
                    !Float32Type::constant(3.15).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)",
                    332
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-0.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)",
                    333
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.1, 1.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)",
                    334
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-0.9, 1.88]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)",
                    335
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[0.0, 3.142]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)",
                    336
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::of(&[-inf, 0.3]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)",
                    337
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-inf, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)",
                    338
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.01, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)",
                    339
                );
                expect_true!(
                    Float32Type::range_with_min_u32(-1.0, 1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)",
                    340
                );
                expect_true!(
                    Float32Type::range_with_min_u32(0.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)",
                    341
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(0.0, 3.142, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)",
                    342
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(3.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)",
                    343
                );
                expect_true!(
                    !Float32Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Any(sv).IsSubtypeOf(t)",
                    344
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    345
                );
            }
        }
        // Range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::range_with_min_u32(-1.0, 3.14159, minus_zero as u32, self.zone());
                expect_true!(
                    !Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::NaN().IsSubtypeOf(t)",
                    352
                );
                expect_true!(
                    !Float32Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)",
                    353
                );
                expect_true!(
                    !Float32Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)",
                    354
                );
                expect_true!(
                    Float32Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)",
                    355
                );
                expect_true!(
                    Float32Type::constant(-0.99).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)",
                    356
                );
                expect_true!(
                    Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::MinusZero().IsSubtypeOf(t)",
                    357
                );
                expect_true!(
                    Float32Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(0.0f).IsSubtypeOf(t)",
                    358
                );
                expect_true!(
                    Float32Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)",
                    359
                );
                expect_true!(
                    !Float32Type::constant(3.15).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)",
                    360
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-0.5]), sv, self.zone())
                            .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    361
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.1, 1.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)",
                    362
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(
                            initializer_list::<f32>::of(&[-0.9, 1.88]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    364
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[0.0, 3.142]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)",
                    365
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::of(&[-inf, 0.3]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)",
                    366
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-inf, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)",
                    367
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.01, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)",
                    368
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::range_with_min_u32(-1.0, 1.0, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    370
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float32Type::range_with_min_u32(0.0, 3.14159, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    372
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(0.0, 3.142, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)",
                    373
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(3.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)",
                    374
                );
                expect_true!(
                    !Float32Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Any(sv).IsSubtypeOf(t)",
                    375
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    376
                );
            }
        }
        // Set (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[-1.0, 3.14159]),
                    nan as u32,
                    self.zone(),
                );
                expect_true!(
                    Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::NaN().IsSubtypeOf(t)",
                    383
                );
                expect_true!(
                    !Float32Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)",
                    384
                );
                expect_true!(
                    !Float32Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)",
                    385
                );
                expect_true!(
                    Float32Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)",
                    386
                );
                expect_true!(
                    !Float32Type::constant(1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)",
                    387
                );
                expect_true!(
                    Float32Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)",
                    388
                );
                expect_true!(
                    !Float32Type::constant(3.1415).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)",
                    389
                );
                expect_true!(
                    !Float32Type::constant(inf).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(inf).IsSubtypeOf(t)",
                    390
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::of(&[-inf, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)",
                    391
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.0, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)",
                    392
                );
                expect_true!(
                    Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.0, 3.14159]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)",
                    393
                );
                expect_true!(
                    !Float32Type::set_initializer_list(
                        initializer_list::<f32>::of(&[3.14159, 3.1416]),
                        sv,
                        self.zone()
                    )
                    .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)",
                    395
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-inf, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)",
                    396
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.01, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)",
                    397
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)",
                    399
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(3.14159, 4.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)",
                    400
                );
                expect_true!(
                    !Float32Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Any(sv).IsSubtypeOf(t)",
                    401
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    402
                );
            }
        }
        // Set (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[-1.0, 3.14159]),
                    no_special_values as u32,
                    self.zone(),
                );
                expect_true!(
                    !Float32Type::nan::<{ Float32Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::NaN().IsSubtypeOf(t)",
                    410
                );
                expect_true!(
                    !Float32Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)",
                    411
                );
                expect_true!(
                    !Float32Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)",
                    412
                );
                expect_true!(
                    Float32Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)",
                    413
                );
                expect_true!(
                    !Float32Type::constant(1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)",
                    414
                );
                expect_true!(
                    Float32Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)",
                    415
                );
                expect_true!(
                    !Float32Type::constant(3.1415).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)",
                    416
                );
                expect_true!(
                    !Float32Type::constant(inf).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Constant(inf).IsSubtypeOf(t)",
                    417
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::of(&[-inf, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)",
                    418
                );
                expect_true!(
                    !Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.0, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)",
                    419
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float32Type::set_initializer_list(
                            initializer_list::<f32>::of(&[-1.0, 3.14159]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    421
                );
                expect_true!(
                    !Float32Type::set_initializer_list(
                        initializer_list::<f32>::of(&[3.14159, 3.1416]),
                        sv,
                        self.zone()
                    )
                    .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)",
                    423
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-inf, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)",
                    424
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.01, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)",
                    425
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(-1.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)",
                    427
                );
                expect_true!(
                    !Float32Type::range_with_min_u32(3.14159, 4.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)",
                    428
                );
                expect_true!(
                    !Float32Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float32Type::Any(sv).IsSubtypeOf(t)",
                    429
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    430
                );
            }
        }
        // -0.0f corner cases
        expect_true!(
            !Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().is_subtype_of(Ptr::to(&mut Float32Type::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f32>::of(&[0.0, 1.0]))).0),
                self.zone()
            ))),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Float32Type::MinusZero().IsSubtypeOf( Float32Type::Set({0.0f, 1.0f}, zone()))",
            436
        );
        expect_true!(
            !Float32Type::constant(0.0)
                .is_subtype_of(Ptr::to(&mut Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>())),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Float32Type::Constant(0.0f).IsSubtypeOf(Float32Type::MinusZero())",
            438
        );
        expect_true!(Float32Type::set_initializer_list(initializer_list::<f32>::of(&[3.2]), minus_zero as u32, self.zone()).is_subtype_of(Ptr::to(&mut Float32Type::range_with_min_u32(0.0, 4.0, minus_zero as u32, self.zone()))), c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc", c"Float32Type::Set({3.2f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(0.0f, 4.0f, kMinusZero, zone()))", 441);
        expect_true_2!(!Float32Type::set_initializer_list(initializer_list::<f32>::of(&[-1.0, 0.0]), minus_zero as u32, self.zone()).is_subtype_of(Ptr::to(&mut Float32Type::range_with_min(-inf, 0.0, self.zone()))), c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc", c"!Float32Type::Set({-1.0f, 0.0f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(-inf, 0.0f, zone()))", 443);
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float32_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Float32".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    267,
                ))
                .0,
            ),
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                267,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                267,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat32Test>(
                    TestFactoryImpl::<TurboshaftTypesTestFloat32Test>::new_turboshaft_types_test_float32_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TurboshaftTypesTestFloat32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestFloat32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestFloat32TestVtable {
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
pub struct TurboshaftTypesTestFloat64Test {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestFloat64Test, base: TurboshaftTypesTest);

impl TurboshaftTypesTestFloat64Test {
    pub unsafe fn test_body(&self) {
        let large_value: f64 = f64::MAX * 0.99;
        let inf: f64 = f64::INFINITY;
        let nan = FloatTypeSpecial::NaN;
        let minus_zero = FloatTypeSpecial::MinusZero;
        let no_special_values = FloatTypeSpecial::NoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_3 = rt::room!([bool; 2]);
            *t_3.p().cast::<bool>().m() = false;
            *t_3.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_3.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::any(nan as u32 | minus_zero as u32);
                expect_true!(
                    Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::NaN().IsSubtypeOf(t)",
                    459
                );
                expect_true!(
                    Float64Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(0.0).IsSubtypeOf(t)",
                    460
                );
                expect_true!(
                    Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::MinusZero().IsSubtypeOf(t)",
                    461
                );
                expect_true!(
                    Float64Type::constant(391.113).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(391.113).IsSubtypeOf(t)",
                    462
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::<f64>::of(&[0.13, 91.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)",
                    463
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::of(&[-100.4, large_value]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)",
                    465
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::of(&[-inf, inf]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)",
                    466
                );
                expect_true!(
                    Float64Type::range_with_min_u32(0.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)",
                    467
                );
                expect_true!(
                    Float64Type::range_with_min_u32(-inf, 12.3, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)",
                    468
                );
                expect_true!(
                    Float64Type::range_with_min_u32(-inf, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)",
                    469
                );
                expect_true!(
                    Float64Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Any(sv).IsSubtypeOf(t)",
                    470
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    471
                );
            }
        }
        // Complete range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::any(minus_zero as u32);
                expect_true!(
                    !Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::NaN().IsSubtypeOf(t)",
                    478
                );
                expect_true!(
                    Float64Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(0.0).IsSubtypeOf(t)",
                    479
                );
                expect_true!(
                    Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::MinusZero().IsSubtypeOf(t)",
                    480
                );
                expect_true!(
                    Float64Type::constant(391.113).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(391.113).IsSubtypeOf(t)",
                    481
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(
                            initializer_list::<f64>::of(&[0.13, 91.0]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    483
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(
                            initializer_list::of(&[-100.4, large_value]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    486
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(initializer_list::of(&[-inf, inf]), sv, self.zone())
                            .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    488
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::range_with_min_u32(0.0, inf, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    490
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::range_with_min_u32(-inf, 12.3, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    492
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::range_with_min_u32(-inf, inf, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    494
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::any(sv).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Any(sv).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    495
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    496
                );
            }
        }
        // Range (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::range_with_min_u32(-1.0, 3.14159, nan as u32 | minus_zero as u32, self.zone());
                expect_true!(
                    Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::NaN().IsSubtypeOf(t)",
                    504
                );
                expect_true!(
                    !Float64Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)",
                    505
                );
                expect_true!(
                    !Float64Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)",
                    506
                );
                expect_true!(
                    Float64Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-1.0).IsSubtypeOf(t)",
                    507
                );
                expect_true!(
                    Float64Type::constant(-0.99).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-0.99).IsSubtypeOf(t)",
                    508
                );
                expect_true!(
                    Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::MinusZero().IsSubtypeOf(t)",
                    509
                );
                expect_true!(
                    Float64Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(0.0).IsSubtypeOf(t)",
                    510
                );
                expect_true!(
                    Float64Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(3.14159).IsSubtypeOf(t)",
                    511
                );
                expect_true!(
                    !Float64Type::constant(3.15).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(3.15).IsSubtypeOf(t)",
                    512
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-0.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)",
                    513
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-1.1, 1.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)",
                    514
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-0.9, 1.88]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)",
                    515
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[0.0, 3.142]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)",
                    516
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::of(&[-inf, 0.3]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)",
                    517
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-inf, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)",
                    518
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.01, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)",
                    519
                );
                expect_true!(
                    Float64Type::range_with_min_u32(-1.0, 1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)",
                    520
                );
                expect_true!(
                    Float64Type::range_with_min_u32(0.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)",
                    521
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(0.0, 3.142, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)",
                    522
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(3.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)",
                    523
                );
                expect_true!(
                    !Float64Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Any(sv).IsSubtypeOf(t)",
                    524
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    525
                );
            }
        }
        // Range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::range_with_min_u32(-1.0, 3.14159, minus_zero as u32, self.zone());
                expect_true!(
                    !Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::NaN().IsSubtypeOf(t)",
                    532
                );
                expect_true!(
                    !Float64Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)",
                    533
                );
                expect_true!(
                    !Float64Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)",
                    534
                );
                expect_true!(
                    Float64Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-1.0).IsSubtypeOf(t)",
                    535
                );
                expect_true!(
                    Float64Type::constant(-0.99).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-0.99).IsSubtypeOf(t)",
                    536
                );
                expect_true!(
                    Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::MinusZero().IsSubtypeOf(t)",
                    537
                );
                expect_true!(
                    Float64Type::constant(0.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(0.0).IsSubtypeOf(t)",
                    538
                );
                expect_true!(
                    Float64Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(3.14159).IsSubtypeOf(t)",
                    539
                );
                expect_true!(
                    !Float64Type::constant(3.15).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(3.15).IsSubtypeOf(t)",
                    540
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-0.5]), sv, self.zone())
                            .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    541
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-1.1, 1.5]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)",
                    542
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(
                            initializer_list::<f64>::of(&[-0.9, 1.88]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    544
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[0.0, 3.142]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)",
                    545
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::of(&[-inf, 0.3]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)",
                    546
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-inf, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)",
                    547
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.01, 0.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)",
                    548
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::range_with_min_u32(-1.0, 1.0, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    550
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(&mut Float64Type::range_with_min_u32(0.0, 3.14159, sv, self.zone()).is_subtype_of(t.p())),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    552
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(0.0, 3.142, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)",
                    553
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(3.0, inf, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)",
                    554
                );
                expect_true!(
                    !Float64Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Any(sv).IsSubtypeOf(t)",
                    555
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    556
                );
            }
        }
        // Set (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[-1.0, 3.14159]),
                    nan as u32,
                    self.zone(),
                );
                expect_true!(
                    Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::NaN().IsSubtypeOf(t)",
                    563
                );
                expect_true!(
                    !Float64Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)",
                    564
                );
                expect_true!(
                    !Float64Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)",
                    565
                );
                expect_true!(
                    Float64Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-1.0).IsSubtypeOf(t)",
                    566
                );
                expect_true!(
                    !Float64Type::constant(1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(1.0).IsSubtypeOf(t)",
                    567
                );
                expect_true!(
                    Float64Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(3.14159).IsSubtypeOf(t)",
                    568
                );
                expect_true!(
                    !Float64Type::constant(3.1415).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)",
                    569
                );
                expect_true!(
                    !Float64Type::constant(inf).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(inf).IsSubtypeOf(t)",
                    570
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::of(&[-inf, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)",
                    571
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-1.0, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)",
                    572
                );
                expect_true!(
                    Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-1.0, 3.14159]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)",
                    573
                );
                expect_true!(
                    !Float64Type::set_initializer_list(
                        initializer_list::<f64>::of(&[3.14159, 3.1416]),
                        sv,
                        self.zone()
                    )
                    .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)",
                    575
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-inf, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)",
                    576
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.01, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)",
                    577
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)",
                    578
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(3.14159, 4.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)",
                    579
                );
                expect_true!(
                    !Float64Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Any(sv).IsSubtypeOf(t)",
                    580
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    581
                );
            }
        }
        // Set (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *t_2.p().cast::<bool>().m() = false;
            *t_2.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t_2.p().raw());
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[-1.0, 3.14159]),
                    no_special_values as u32,
                    self.zone(),
                );
                expect_true!(
                    !Float64Type::nan::<{ Float64Type::KIND as u8 }>().is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::NaN().IsSubtypeOf(t)",
                    588
                );
                expect_true!(
                    !Float64Type::constant(-100.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)",
                    589
                );
                expect_true!(
                    !Float64Type::constant(-1.01).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)",
                    590
                );
                expect_true!(
                    Float64Type::constant(-1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(-1.0).IsSubtypeOf(t)",
                    591
                );
                expect_true!(
                    !Float64Type::constant(1.0).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(1.0).IsSubtypeOf(t)",
                    592
                );
                expect_true!(
                    Float64Type::constant(3.14159).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float64Type::Constant(3.14159).IsSubtypeOf(t)",
                    593
                );
                expect_true!(
                    !Float64Type::constant(3.1415).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)",
                    594
                );
                expect_true!(
                    !Float64Type::constant(inf).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Constant(inf).IsSubtypeOf(t)",
                    595
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::of(&[-inf, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)",
                    596
                );
                expect_true!(
                    !Float64Type::set_initializer_list(initializer_list::<f64>::of(&[-1.0, 0.0]), sv, self.zone())
                        .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)",
                    597
                );
                expect_eq!(
                    Ptr::to(&mut !with_nan),
                    Ptr::to(
                        &mut Float64Type::set_initializer_list(
                            initializer_list::<f64>::of(&[-1.0, 3.14159]),
                            sv,
                            self.zone()
                        )
                        .is_subtype_of(t.p())
                    ),
                    bool,
                    bool,
                    c"!with_nan",
                    c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)",
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    599
                );
                expect_true!(
                    !Float64Type::set_initializer_list(
                        initializer_list::<f64>::of(&[3.14159, 3.1416]),
                        sv,
                        self.zone()
                    )
                    .is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)",
                    601
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-inf, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)",
                    602
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.01, -1.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)",
                    603
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(-1.0, 3.14159, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)",
                    604
                );
                expect_true!(
                    !Float64Type::range_with_min_u32(3.14159, 4.0, sv, self.zone()).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)",
                    605
                );
                expect_true!(
                    !Float64Type::any(sv).is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Any(sv).IsSubtypeOf(t)",
                    606
                );
                expect_true_2!(
                    t.is_subtype_of(t.p()),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"t.IsSubtypeOf(t)",
                    607
                );
            }
        }
        // -0.0 corner cases
        expect_true!(
            !Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().is_subtype_of(Ptr::to(&mut Float64Type::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[0.0, 1.0]))).0),
                self.zone()
            ))),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Float64Type::MinusZero().IsSubtypeOf( Float64Type::Set({0.0, 1.0}, zone()))",
            613
        );
        expect_true!(
            !Float64Type::constant(0.0)
                .is_subtype_of(Ptr::to(&mut Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>())),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Float64Type::Constant(0.0).IsSubtypeOf(Float64Type::MinusZero())",
            615
        );
        expect_true!(Float64Type::set_initializer_list(initializer_list::<f64>::of(&[3.2]), minus_zero as u32, self.zone()).is_subtype_of(Ptr::to(&mut Float64Type::range_with_min_u32(0.0, 4.0, minus_zero as u32, self.zone()))), c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc", c"Float64Type::Set({3.2}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(0.0, 4.0, kMinusZero, zone()))", 618);
        expect_true_2!(Float64Type::set_initializer_list(initializer_list::<f64>::of(&[0.0]), minus_zero as u32, self.zone()).is_subtype_of(Ptr::to(&mut Float64Type::range_with_min_u32(-inf, 0.0, minus_zero as u32, self.zone()))), c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc", c"Float64Type::Set({0.0}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(-inf, 0.0, kMinusZero, zone()))", 621);
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float64_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Float64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    447,
                ))
                .0,
            ),
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                447,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(),
                447,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat64Test>(
                    TestFactoryImpl::<TurboshaftTypesTestFloat64Test>::new_turboshaft_types_test_float64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TurboshaftTypesTestFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestFloat64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestFloat64TestVtable {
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
pub struct TurboshaftTypesTestWord32LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestWord32LeastUpperBoundTest, base: TurboshaftTypesTest);

impl TurboshaftTypesTestWord32LeastUpperBoundTest {
    pub unsafe fn test_body(&self) {
        let check_lub_is = move |lhs: Ptr<Word32Type>, rhs: Ptr<Word32Type>, expected: Ptr<Word32Type>| {
            expect_true_2!(
                expected.is_subtype_of(Ptr::to(&mut Word32Type::least_upper_bound(lhs, rhs, self.zone()))),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"expected.IsSubtypeOf(Word32Type::LeastUpperBound(lhs, rhs, zone()))",
                629
            );
        };
        let lhs = Word32Type::range_with_from(100, 400, self.zone());
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(50, 350, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(50, 400, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(150, 600, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(100, 600, self.zone())),
        );
        check_lub_is(lhs.p(), Ptr::to(&mut Word32Type::range_with_from(150, 350, self.zone())), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(350, 0, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(100, 0, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(400, 100, self.zone())),
            Ptr::to(&mut Word32Type::any()),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(600, 0, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(600, 400, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(300, 150, self.zone())),
            Ptr::to(&mut Word32Type::any()),
        );
        let lhs = Word32Type::constant(18);
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::constant(1119)),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[18, 1119]), self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::constant(0)),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 18]), self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(40, 100, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(18, 100, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::range_with_from(4, 90, self.zone())),
            Ptr::to(&mut Word32Type::range_with_from(4, 90, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1, 2, 3]), self.zone())),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1, 2, 3, 18]), self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word32Type::constant(u32::MAX)),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[18, u32::MAX]), self.zone())),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word32_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word32LeastUpperBound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 625)).0), get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 625), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 625), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord32LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestWord32LeastUpperBoundTest>::new_turboshaft_types_test_word32_least_upper_bound_test())).0).release().cast())
    };
}

impl TurboshaftTypesTestWord32LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWord32LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWord32LeastUpperBoundTestVtable {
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
pub struct TurboshaftTypesTestWord64LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestWord64LeastUpperBoundTest, base: TurboshaftTypesTest);

impl TurboshaftTypesTestWord64LeastUpperBoundTest {
    pub unsafe fn test_body(&self) {
        let check_lub_is = move |lhs: Ptr<Word64Type>, rhs: Ptr<Word64Type>, expected: Ptr<Word64Type>| {
            expect_true_2!(
                expected.is_subtype_of(Ptr::to(&mut Word64Type::least_upper_bound(lhs, rhs, self.zone()))),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"expected.IsSubtypeOf(Word64Type::LeastUpperBound(lhs, rhs, zone()))",
                670
            );
        };
        let lhs = Word64Type::range_with_from(100, 400, self.zone());
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(50, 350, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(50, 400, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(150, 600, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(100, 600, self.zone())),
        );
        check_lub_is(lhs.p(), Ptr::to(&mut Word64Type::range_with_from(150, 350, self.zone())), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(350, 0, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(100, 0, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(400, 100, self.zone())),
            Ptr::to(&mut Word64Type::any()),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(600, 0, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(600, 400, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(300, 150, self.zone())),
            Ptr::to(&mut Word64Type::any()),
        );
        let lhs = Word64Type::constant(18);
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::constant(1119)),
            Ptr::to(&mut Word64Type::set_initializer_list(initializer_list::<usize>::of(&[18, 1119]), self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::constant(0)),
            Ptr::to(&mut Word64Type::set_initializer_list(initializer_list::<usize>::of(&[0, 18]), self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(40, 100, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(18, 100, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(4, 90, self.zone())),
            Ptr::to(&mut Word64Type::range_with_from(4, 90, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::range_with_from(0, 3, self.zone())),
            Ptr::to(&mut Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[0, 1, 2, 3, 18]),
                self.zone(),
            )),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Word64Type::constant(usize::MAX)),
            Ptr::to(&mut Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[18, usize::MAX]),
                self.zone(),
            )),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word64_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word64LeastUpperBound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 666)).0), get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 666), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 666), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord64LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestWord64LeastUpperBoundTest>::new_turboshaft_types_test_word64_least_upper_bound_test())).0).release().cast())
    };
}

impl TurboshaftTypesTestWord64LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWord64LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWord64LeastUpperBoundTestVtable {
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
pub struct TurboshaftTypesTestFloat32LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestFloat32LeastUpperBoundTest, base: TurboshaftTypesTest);

impl TurboshaftTypesTestFloat32LeastUpperBoundTest {
    pub unsafe fn test_body(&self) {
        let check_lub_is = move |lhs: Ptr<Float32Type>, rhs: Ptr<Float32Type>, expected: Ptr<Float32Type>| {
            expect_true_2!(
                expected.is_subtype_of(Ptr::to(&mut Float32Type::least_upper_bound(lhs, rhs, self.zone()))),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"expected.IsSubtypeOf(Float32Type::LeastUpperBound(lhs, rhs, zone()))",
                711
            );
        };
        let nan = FloatTypeSpecial::NaN;
        let lhs = Float32Type::range_with_min(-32.19, 94.07, self.zone());
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
            Ptr::to(&mut Float32Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
        );
        check_lub_is(lhs.p(), Ptr::to(&mut Float32Type::constant(0.0)), lhs.p());
        check_lub_is(lhs.p(), Ptr::to(&mut Float32Type::range_with_min(-19.9, 31.29, self.zone())), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::range_with_min(-91.22, -40.0, self.zone())),
            Ptr::to(&mut Float32Type::range_with_min(-91.22, 94.07, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::range_with_min(0.0, 1993.0, self.zone())),
            Ptr::to(&mut Float32Type::range_with_min(-32.19, 1993.0, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::range_with_min_u32(-100.0, 100.0, nan as u32, self.zone())),
            Ptr::to(&mut Float32Type::range_with_min_u32(-100.0, 100.0, nan as u32, self.zone())),
        );
        let lhs = Float32Type::constant(-0.04);
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::nan::<{ Float32Type::KIND as u8 }>()),
            Ptr::to(&mut Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[-0.04]),
                nan as u32,
                self.zone(),
            )),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::constant(17.14)),
            Ptr::to(&mut Float32Type::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f32>::of(&[-0.04, 17.14]))).0),
                self.zone(),
            )),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::range_with_min(-75.4, -12.7, self.zone())),
            Ptr::to(&mut Float32Type::range_with_min(-75.4, -0.04, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[0.04]),
                nan as u32,
                self.zone(),
            )),
            Ptr::to(&mut Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[-0.04, 0.04]),
                nan as u32,
                self.zone(),
            )),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float32_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32LeastUpperBound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 707)).0), get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 707), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 707), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat32LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestFloat32LeastUpperBoundTest>::new_turboshaft_types_test_float32_least_upper_bound_test())).0).release().cast())
    };
}

impl TurboshaftTypesTestFloat32LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestFloat32LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestFloat32LeastUpperBoundTestVtable {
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
pub struct TurboshaftTypesTestFloat64LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestFloat64LeastUpperBoundTest, base: TurboshaftTypesTest);

impl TurboshaftTypesTestFloat64LeastUpperBoundTest {
    pub unsafe fn test_body(&self) {
        let check_lub_is = move |lhs: Ptr<Float64Type>, rhs: Ptr<Float64Type>, expected: Ptr<Float64Type>| {
            expect_true_2!(
                expected.is_subtype_of(Ptr::to(&mut Float64Type::least_upper_bound(lhs, rhs, self.zone()))),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"expected.IsSubtypeOf(Float64Type::LeastUpperBound(lhs, rhs, zone()))",
                750
            );
        };
        let nan = FloatTypeSpecial::NaN;
        let lhs = Float64Type::range_with_min(-32.19, 94.07, self.zone());
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
            Ptr::to(&mut Float64Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::range_with_min_u32(-32.19, 94.07, nan as u32, self.zone())),
        );
        check_lub_is(lhs.p(), Ptr::to(&mut Float64Type::constant(0.0)), lhs.p());
        check_lub_is(lhs.p(), Ptr::to(&mut Float64Type::range_with_min(-19.9, 31.29, self.zone())), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::range_with_min(-91.22, -40.0, self.zone())),
            Ptr::to(&mut Float64Type::range_with_min(-91.22, 94.07, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::range_with_min(0.0, 1993.0, self.zone())),
            Ptr::to(&mut Float64Type::range_with_min(-32.19, 1993.0, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::range_with_min_u32(-100.0, 100.0, nan as u32, self.zone())),
            Ptr::to(&mut Float64Type::range_with_min_u32(-100.0, 100.0, nan as u32, self.zone())),
        );
        let lhs = Float64Type::constant(-0.04);
        check_lub_is(lhs.p(), lhs.p(), lhs.p());
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::nan::<{ Float64Type::KIND as u8 }>()),
            Ptr::to(&mut Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[-0.04]),
                nan as u32,
                self.zone(),
            )),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::constant(17.14)),
            Ptr::to(&mut Float64Type::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[-0.04, 17.14]))).0),
                self.zone(),
            )),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::range_with_min(-75.4, -12.7, self.zone())),
            Ptr::to(&mut Float64Type::range_with_min(-75.4, -0.04, self.zone())),
        );
        check_lub_is(
            lhs.p(),
            Ptr::to(&mut Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[0.04]),
                nan as u32,
                self.zone(),
            )),
            Ptr::to(&mut Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[-0.04, 0.04]),
                nan as u32,
                self.zone(),
            )),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float64_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64LeastUpperBound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 746)).0), get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 746), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 746), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat64LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestFloat64LeastUpperBoundTest>::new_turboshaft_types_test_float64_least_upper_bound_test())).0).release().cast())
    };
}

impl TurboshaftTypesTestFloat64LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestFloat64LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestFloat64LeastUpperBoundTestVtable {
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
pub struct TurboshaftTypesTestWordIntersectWrappingRangesTest {
    pub base: TurboshaftTypesTest,
}

rt::derives!(TurboshaftTypesTestWordIntersectWrappingRangesTest, base: TurboshaftTypesTest);

impl TurboshaftTypesTestWordIntersectWrappingRangesTest {
    pub unsafe fn test_body(&self) {
        let max32: u32 = u32::MAX;
        // Case 1: Disjoint wrapping ranges (no overlap in the middle):
        // lhs: |-------|                        |---|
        //           lhs_to (50)          lhs_from (max - 100)
        //
        // rhs: |---|                   |------------|
        //       rhs_to (20)      rhs_from (max - 200)
        //
        // res: |---|                            |---|
        //       res_to (20)             res_from (max - 100)
        {
            let lhs = Word32Type::range_with_from(max32.wrapping_sub(100), 50, self.zone());
            let rhs = Word32Type::range_with_from(max32.wrapping_sub(200), 20, self.zone());
            expect_true!(
                lhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"lhs.is_wrapping()",
                800
            );
            expect_true!(
                rhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"rhs.is_wrapping()",
                801
            );
            let res = Word32Type::intersect(lhs.p(), rhs.p(), ResolutionMode::PreciseOrInvalid, self.zone());
            assert_true!(
                res.is_word32(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.IsWord32()",
                805
            );
            expect_true!(
                res.as_word32().is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().is_wrapping()",
                806
            );
            expect_true!(
                res.as_word32().equals(Ptr::to(&mut Word32Type::range_with_from(
                    max32.wrapping_sub(100),
                    20,
                    self.zone()
                ))),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Equals(Word32Type::Range(max32 - 100, 20, zone()))",
                808
            );
            expect_true!(
                res.as_word32().contains(0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(0)",
                809
            );
            expect_true!(
                res.as_word32().contains(20),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(20)",
                810
            );
            expect_false!(
                res.as_word32().contains(21),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(21)",
                811
            );
            expect_false!(
                res.as_word32().contains(max32.wrapping_sub(101)),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(max32 - 101)",
                812
            );
            expect_true!(
                res.as_word32().contains(max32.wrapping_sub(100)),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(max32 - 100)",
                813
            );
            expect_true_2!(
                res.as_word32().contains(max32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(max32)",
                814
            );
        }
        // Case 2: Overlapping wrapping ranges (producing 3 disconnected intervals):
        // lhs: |-------------------|               |
        //                       lhs_to          lhs_from (max)
        //
        // rhs: |-------|    |----------------------|
        //           rhs_to rhs_from
        //
        // res: |-------|    |------|               |
        //       (not representable as a single range)
        //
        // Middle interval [2126514467, 2438280307] is in both lhs and rhs.
        {
            let lhs = Word32Type::range_with_from(u32::MAX, 2438280307, self.zone());
            let rhs = Word32Type::range_with_from(2126514467, 829474146, self.zone());
            expect_true!(
                lhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"lhs.is_wrapping()",
                831
            );
            expect_true!(
                rhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"rhs.is_wrapping()",
                832
            );
            // In PreciseOrInvalid mode, must return Invalid since 3 intervals cannot be
            // represented.
            let res_precise = Word32Type::intersect(lhs.p(), rhs.p(), ResolutionMode::PreciseOrInvalid, self.zone());
            expect_true!(
                res_precise.is_invalid(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_precise.IsInvalid()",
                838
            );
            // In OverApproximate mode, the returned type must contain all points in
            // both lhs and rhs, including the middle intersection point 2438280307u.
            let res_over = Word32Type::intersect(lhs.p(), rhs.p(), ResolutionMode::OverApproximate, self.zone());
            assert_true!(
                res_over.is_word32(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_over.IsWord32()",
                844
            );
            expect_true!(
                res_over.as_word32().is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_over.AsWord32().is_wrapping()",
                845
            );
            expect_true!(
                lhs.contains(2438280307),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"lhs.Contains(2438280307u)",
                846
            );
            expect_true!(
                rhs.contains(2438280307),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"rhs.Contains(2438280307u)",
                847
            );
            expect_true!(
                res_over.as_word32().contains(2438280307),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_over.AsWord32().Contains(2438280307u)",
                848
            );
            expect_true!(
                res_over.as_word32().contains(0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_over.AsWord32().Contains(0u)",
                849
            );
            expect_true!(
                res_over.as_word32().contains(u32::MAX),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_over.AsWord32().Contains(4294967295u)",
                850
            );
            // In GreatestLowerBound mode, returns the wrapping candidate
            // [max, min(lhs_to, rhs_to)] = [4294967295, 829474146].
            let res_glb = Word32Type::intersect(lhs.p(), rhs.p(), ResolutionMode::GreatestLowerBound, self.zone());
            assert_true!(
                res_glb.is_word32(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_glb.IsWord32()",
                856
            );
            expect_true!(
                res_glb.as_word32().is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_glb.AsWord32().is_wrapping()",
                857
            );
            expect_true!(
                res_glb.as_word32().contains(0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_glb.AsWord32().Contains(0u)",
                858
            );
            expect_true!(
                res_glb.as_word32().contains(u32::MAX),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_glb.AsWord32().Contains(4294967295u)",
                859
            );
            expect_false_2!(
                res_glb.as_word32().contains(2438280307),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res_glb.AsWord32().Contains(2438280307u)",
                860
            );
        }
        // Case 3: Small wrapping range intersection that normalizes to a Set:
        // lhs: |                               |---|
        //   lhs_to (0)                 lhs_from (max - 10)
        //
        // rhs: |-------|                           |
        //           rhs_to (100)         rhs_from (max)
        //
        // res: |                                   |
        //   res_to (0)                   res_from (max)
        // -> {0, max} (normalized to Set)
        {
            let lhs = Word32Type::range_with_from(max32.wrapping_sub(10), 0, self.zone());
            let rhs = Word32Type::range_with_from(max32, 100, self.zone());
            expect_true!(
                lhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"lhs.is_wrapping()",
                876
            );
            expect_true!(
                rhs.is_wrapping(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"rhs.is_wrapping()",
                877
            );
            let res = Word32Type::intersect(lhs.p(), rhs.p(), ResolutionMode::PreciseOrInvalid, self.zone());
            assert_true!(
                res.is_word32(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.IsWord32()",
                881
            );
            expect_true!(
                res.as_word32().is_set(),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().is_set()",
                882
            );
            expect_eq!(
                Ptr::to(&mut res.as_word32().set_size()),
                Ptr::to(&mut 2),
                i32,
                i32,
                c"res.AsWord32().set_size()",
                c"2",
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                883
            );
            expect_true!(
                res.as_word32().contains(0),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(0)",
                884
            );
            expect_true!(
                res.as_word32().contains(max32),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(max32)",
                885
            );
            expect_false!(
                res.as_word32().contains(1),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(1)",
                886
            );
            expect_false_2!(
                res.as_word32().contains(max32.wrapping_sub(1)),
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                c"res.AsWord32().Contains(max32 - 1)",
                887
            );
        }
        // 4. Same test with Word64Type
        let max64: usize = usize::MAX;
        let lhs = Word64Type::range_with_from(max64.wrapping_sub(10), 0, self.zone());
        let rhs = Word64Type::range_with_from(max64, 100, self.zone());
        expect_true!(
            lhs.is_wrapping(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"lhs.is_wrapping()",
            895
        );
        expect_true!(
            rhs.is_wrapping(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"rhs.is_wrapping()",
            896
        );
        let res = Word64Type::intersect(lhs.p(), rhs.p(), ResolutionMode::PreciseOrInvalid, self.zone());
        assert_true!(
            res.is_word64(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"res.IsWord64()",
            900
        );
        expect_true!(
            res.as_word64().is_set(),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"res.AsWord64().is_set()",
            901
        );
        expect_eq!(
            Ptr::to(&mut res.as_word64().set_size()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"res.AsWord64().set_size()",
            c"2",
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            902
        );
        expect_true!(
            res.as_word64().contains(0),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"res.AsWord64().Contains(0)",
            903
        );
        expect_true_2!(
            res.as_word64().contains(max64),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"res.AsWord64().Contains(max64)",
            904
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word_intersect_wrapping_ranges_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WordIntersectWrappingRanges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 785)).0), get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 785), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".p(), 785), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWordIntersectWrappingRangesTest>(TestFactoryImpl::<TurboshaftTypesTestWordIntersectWrappingRangesTest>::new_turboshaft_types_test_word_intersect_wrapping_ranges_test())).0).release().cast())
    };
}

impl TurboshaftTypesTestWordIntersectWrappingRangesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TurboshaftTypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TurboshaftTypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWordIntersectWrappingRangesTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWordIntersectWrappingRangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWordIntersectWrappingRangesTestVtable {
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
