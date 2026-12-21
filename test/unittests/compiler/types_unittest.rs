// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/types-unittest.cc

use std::ptr;
use crate::include::v8_internal::{smi_values_are31_bits, smi_values_are32_bits};
use crate::lib::memory::{
    UniquePtrTypesTestBitsetGlbTest, UniquePtrTypesTestBitsetLubTest, UniquePtrTypesTestBitsetTypeTest,
    UniquePtrTypesTestConstantTypeTest, UniquePtrTypesTestDistributivityTest, UniquePtrTypesTestGetRangeTest,
    UniquePtrTypesTestIntersectTest, UniquePtrTypesTestIs1Test, UniquePtrTypesTestIs2Test,
    UniquePtrTypesTestIsSomeTypeTest, UniquePtrTypesTestMaybeTest, UniquePtrTypesTestMinMaxTest,
    UniquePtrTypesTestRangeTypeTest, UniquePtrTypesTestUnion1Test, UniquePtrTypesTestUnion2Test,
    UniquePtrTypesTestUnion3Test, UniquePtrTypesTestUnion4Test, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::utility::swap_mut;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::Vector;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::turbofan_types::{Type, UnionType};
use crate::src::handles::handles::{Handle, HandleScope, Handle_2};
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::heap_object::is_heap_number;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::strings::string_hasher::StringHasher;
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_types_test;
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// Testing auxiliaries (breaking the Type abstraction).

pub unsafe fn is_integer(x: f64) -> bool {
    // Allows for infinities.
    rt::math::nearbyint(x) == x && !is_minus_zero(x)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest {
    pub base: TestWithNativeContextAndZone,
    pub t: Types,
}

rt::derives!(TypesTest, base: TestWithNativeContextAndZone);

impl TypesTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_VTABLE));
        self.t.destroy();
        TestWithNativeContextAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_VTABLE));
        self.t.construct(
            self.zone(),
            TestWithNativeContext::isolate(self),
            TestWithNativeContext::isolate(self).random_number_generator(),
        );
    }

    #[inline]
    pub unsafe fn is_bitset(&self, type_: Type) -> bool { type_.is_bitset() }

    #[inline]
    pub unsafe fn is_union(&self, type_: Type) -> bool { type_.is_union_for_testing() }

    #[inline]
    pub unsafe fn as_bitset(&self, type_: Type) -> usize { type_.as_bitset_for_testing() }

    #[inline]
    pub unsafe fn as_union(&self, type_: Type) -> Ptr<UnionType> { type_.as_union_for_testing() }

    #[inline]
    pub unsafe fn equal(&self, type1: Type, type2: Type) -> bool {
        type1.equals(type2)
            && self.is_bitset(type1) == self.is_bitset(type2)
            && self.is_union(type1) == self.is_union(type2)
            && type1.num_constants() == type2.num_constants()
            && (!self.is_bitset(type1) || self.as_bitset(type1) == self.as_bitset(type2))
            && (!self.is_union(type1)
                || self.as_union(type1).length_for_testing() == self.as_union(type2).length_for_testing())
    }

    #[inline]
    pub unsafe fn check_equal(&self, type1: Type, type2: Type) {
        check!(self.equal(type1, type2), c"Equal(type1, type2)");
    }

    #[inline]
    pub unsafe fn check_sub(&self, type1: Type, type2: Type) {
        check!(type1.is(type2), c"type1.Is(type2)");
        check!(!type2.is(type1), c"!type2.Is(type1)");
        if self.is_bitset(type1) && self.is_bitset(type2) {
            check!(self.as_bitset(type1) != self.as_bitset(type2), c"this->AsBitset(type1) != this->AsBitset(type2)");
        }
    }

    #[inline]
    pub unsafe fn check_sub_or_equal(&self, type1: Type, type2: Type) {
        check!(type1.is(type2), c"type1.Is(type2)");
        if self.is_bitset(type1) && self.is_bitset(type2) {
            check!(
                (self.as_bitset(type1) | self.as_bitset(type2)) == self.as_bitset(type2),
                c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn check_unordered(&self, type1: Type, type2: Type) {
        check!(!type1.is(type2), c"!type1.Is(type2)");
        check!(!type2.is(type1), c"!type2.Is(type1)");
        if self.is_bitset(type1) && self.is_bitset(type2) {
            check!(self.as_bitset(type1) != self.as_bitset(type2), c"this->AsBitset(type1) != this->AsBitset(type2)");
        }
    }

    #[inline]
    pub unsafe fn check_overlap(&self, type1: Type, type2: Type) {
        check!(type1.maybe(type2), c"type1.Maybe(type2)");
        check!(type2.maybe(type1), c"type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn check_disjoint(&self, type1: Type, type2: Type) {
        check!(!type1.is(type2), c"!type1.Is(type2)");
        check!(!type2.is(type1), c"!type2.Is(type1)");
        check!(!type1.maybe(type2), c"!type1.Maybe(type2)");
        check!(!type2.maybe(type1), c"!type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn is_some_type(&self) {
        for t in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check_eq!(1, self.is_bitset(t) as i32 + t.is_heap_constant() as i32 + t.is_range() as i32 + t.is_other_number_constant() as i32 + self.is_union(t) as i32, c"1 == this->IsBitset(t) + t.IsHeapConstant() + t.IsRange() + t.IsOtherNumberConstant() + this->IsUnion(t)");
        }
    }

    #[inline]
    pub unsafe fn bitset(&self) {
        // None and Any are bitsets.
        check!(self.is_bitset(self.t.none), c"this->IsBitset(T.None)");
        check!(self.is_bitset(self.t.any), c"this->IsBitset(T.Any)");
        check!(0 == self.as_bitset(self.t.none), c"bitset(0) == this->AsBitset(T.None)");
        check!(
            0xFFFFFFFFFFFFFFFE == self.as_bitset(self.t.any),
            c"bitset(0xFFFFFFFFFFFFFFFEu) == this->AsBitset(T.Any)"
        );
        // Union(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                check!(
                    !(self.is_bitset(type1) && self.is_bitset(type2)) || self.is_bitset(union12),
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // intersect(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let intersect12 = self.t.intersect(type1, type2);
                check!(
                    !(self.is_bitset(type1) && self.is_bitset(type2)) || self.is_bitset(intersect12),
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(intersect12)"
                );
            }
        }
        // Union(T1, T2) is bitset if T2 is bitset and T1.Is(T2)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                check!(
                    !(self.is_bitset(type2) && type1.is(type2)) || self.is_bitset(union12),
                    c"!(this->IsBitset(type2) && type1.Is(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // Union(T1, T2) is bitwise disjunction for bitsets T1,T2
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                if self.is_bitset(type1) && self.is_bitset(type2) {
                    check!(
                        (self.as_bitset(type1) | self.as_bitset(type2)) == self.as_bitset(union12),
                        c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(union12)"
                    );
                }
            }
        }
        // intersect(T1, T2) is bitwise conjunction for bitsets T1,T2 (modulo None)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                if self.is_bitset(type1) && self.is_bitset(type2) {
                    let intersect12 = self.t.intersect(type1, type2);
                    let bits = self.as_bitset(type1) & self.as_bitset(type2);
                    check!(bits == self.as_bitset(intersect12), c"bits == this->AsBitset(intersect12)");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn constant(&self) {
        // Constructor
        for value in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
            let type_ = self.t.constant_object(value);
            check!(
                type_.is_bitset() || type_.is_heap_constant() || type_.is_other_number_constant() || type_.is_range(),
                c"type.IsBitset() || type.IsHeapConstant() || type.IsOtherNumberConstant() || type.IsRange()"
            );
        }
        // Value attribute
        for value in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
            let type_ = self.t.constant_object(value);
            if type_.is_heap_constant() {
                check!(
                    value.address() == type_.as_heap_constant().value().base.address(),
                    c"value.address() == type.AsHeapConstant()->Value().address()"
                );
            } else if type_.is_other_number_constant() {
                check!(is_heap_number(value.deref_object()), c"IsHeapNumber(*value)");
                check!(
                    Object::number_value_object(value.deref_object()) == type_.as_other_number_constant().value(),
                    c"Object::NumberValue(*value) == type.AsOtherNumberConstant()->Value()"
                );
            } else if type_.is_range() {
                check!(type_.is_range(), c"type.IsRange()");
                let v = Object::number_value_object(value.deref_object());
                check!(
                    v == type_.as_range().min() && v == type_.as_range().max(),
                    c"v == type.AsRange()->Min() && v == type.AsRange()->Max()"
                );
            } else {
                check!(
                    type_.is_singleton() || type_.is(Type::hole()) || type_.is(Type::string()),
                    c"type.IsSingleton() || type.Is(Type::Hole()) || type.Is(Type::String())"
                );
            }
        }
        // Functionality & Injectivity: Constant(V1) = Constant(V2) iff V1 = V2
        for value1 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
            for value2 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
                let type1 = self.t.constant_object(value1);
                let type2 = self.t.constant_object(value2);
                if type1.is_other_number_constant() && type2.is_other_number_constant() {
                    check!(self.equal(type1, type2) == (type1.as_other_number_constant().value() == type2.as_other_number_constant().value()), c"Equal(type1, type2) == (type1.AsOtherNumberConstant()->Value() == type2.AsOtherNumberConstant()->Value())");
                } else if type1.is_range() && type2.is_range() {
                    check!(self.equal(type1, type2) == (type1.as_range().min() == type2.as_range().min() && type1.as_range().max() == type2.as_range().max()), c"Equal(type1, type2) == ((type1.AsRange()->Min() == type2.AsRange()->Min()) && (type1.AsRange()->Max() == type2.AsRange()->Max()))");
                } else if type1.is_singleton() || type2.is_singleton() {
                    check!(
                        self.equal(type1, type2) == value1.deref_object().eq(value2.deref_object().base),
                        c"Equal(type1, type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Typing of numbers
        let fac = TestWithNativeContext::isolate(self).factory();
        check!(self.t.constant(0.0).is(self.t.unsigned_small), c"T.Constant(0).Is(T.UnsignedSmall)");
        check!(self.t.constant(1.0).is(self.t.unsigned_small), c"T.Constant(1).Is(T.UnsignedSmall)");
        check!(self.t.constant(42.0).equals(self.t.range(42.0, 42.0)), c"T.Constant(42).Equals(T.Range(42, 42))");
        check!(self.t.constant(1073741823.0).is(self.t.unsigned_small), c"T.Constant(0x3FFFFFFF).Is(T.UnsignedSmall)");
        check!(self.t.constant(-1.0).is(self.t.negative31), c"T.Constant(-1).Is(T.Negative31)");
        check!(self.t.constant(-1073741823.0).is(self.t.negative31), c"T.Constant(-0x3FFFFFFF).Is(T.Negative31)");
        check!(self.t.constant(-1073741824.0).is(self.t.negative31), c"T.Constant(-0x40000000).Is(T.Negative31)");
        check!(self.t.constant(1073741824.0).is(self.t.unsigned31), c"T.Constant(0x40000000).Is(T.Unsigned31)");
        check!(!self.t.constant(1073741824.0).is(self.t.unsigned30), c"!T.Constant(0x40000000).Is(T.Unsigned30)");
        check!(self.t.constant(2147483647.0).is(self.t.unsigned31), c"T.Constant(0x7FFFFFFF).Is(T.Unsigned31)");
        check!(!self.t.constant(2147483647.0).is(self.t.unsigned30), c"!T.Constant(0x7FFFFFFF).Is(T.Unsigned30)");
        check!(self.t.constant(-1073741825.0).is(self.t.negative32), c"T.Constant(-0x40000001).Is(T.Negative32)");
        check!(!self.t.constant(-1073741825.0).is(self.t.negative31), c"!T.Constant(-0x40000001).Is(T.Negative31)");
        check!(self.t.constant(-2147483647.0).is(self.t.negative32), c"T.Constant(-0x7FFFFFFF).Is(T.Negative32)");
        check!(
            !self.t.constant((-0x7FFFFFFFi32 - 1) as f64).is(self.t.negative31),
            c"!T.Constant(-0x7FFFFFFF - 1).Is(T.Negative31)"
        );
        if smi_values_are31_bits() {
            check!(
                !self.t.constant(1073741824.0).is(self.t.unsigned_small),
                c"!T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            check!(
                !self.t.constant(2147483647.0).is(self.t.unsigned_small),
                c"!T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            check!(
                !self.t.constant(-1073741825.0).is(self.t.signed_small),
                c"!T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            check!(
                !self.t.constant((-0x7FFFFFFFi32 - 1) as f64).is(self.t.signed_small),
                c"!T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        } else {
            check!(smi_values_are32_bits(), c"SmiValuesAre32Bits()");
            check!(
                self.t.constant(1073741824.0).is(self.t.unsigned_small),
                c"T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            check!(
                self.t.constant(2147483647.0).is(self.t.unsigned_small),
                c"T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            check!(
                self.t.constant(-1073741825.0).is(self.t.signed_small),
                c"T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            check!(
                self.t.constant((-0x7FFFFFFFi32 - 1) as f64).is(self.t.signed_small),
                c"T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        }
        check!(self.t.constant(2147483648.0).is(self.t.unsigned32), c"T.Constant(0x80000000u).Is(T.Unsigned32)");
        check!(!self.t.constant(2147483648.0).is(self.t.unsigned31), c"!T.Constant(0x80000000u).Is(T.Unsigned31)");
        check!(self.t.constant(4294967295.0).is(self.t.unsigned32), c"T.Constant(0xFFFFFFFFu).Is(T.Unsigned32)");
        check!(!self.t.constant(4294967295.0).is(self.t.unsigned31), c"!T.Constant(0xFFFFFFFFu).Is(T.Unsigned31)");
        check!(
            self.t.constant(4294967295.0 + 1.0).is(self.t.plain_number),
            c"T.Constant(0xFFFFFFFFu + 1.0).Is(T.PlainNumber)"
        );
        check!(
            !self.t.constant(4294967295.0 + 1.0).is(self.t.integral32),
            c"!T.Constant(0xFFFFFFFFu + 1.0).Is(T.Integral32)"
        );
        check!(
            self.t.constant(-2147483647.0 - 2.0).is(self.t.plain_number),
            c"T.Constant(-0x7FFFFFFF - 2.0).Is(T.PlainNumber)"
        );
        check!(
            !self.t.constant(-2147483647.0 - 2.0).is(self.t.integral32),
            c"!T.Constant(-0x7FFFFFFF - 2.0).Is(T.Integral32)"
        );
        check!(self.t.constant(0.1).is(self.t.plain_number), c"T.Constant(0.1).Is(T.PlainNumber)");
        check!(!self.t.constant(0.1).is(self.t.integral32), c"!T.Constant(0.1).Is(T.Integral32)");
        check!(self.t.constant(-10.1).is(self.t.plain_number), c"T.Constant(-10.1).Is(T.PlainNumber)");
        check!(!self.t.constant(-10.1).is(self.t.integral32), c"!T.Constant(-10.1).Is(T.Integral32)");
        check!(self.t.constant(10e60).is(self.t.plain_number), c"T.Constant(10e60).Is(T.PlainNumber)");
        check!(!self.t.constant(10e60).is(self.t.integral32), c"!T.Constant(10e60).Is(T.Integral32)");
        check!(self.t.constant(-1.0 * 0.0).is(self.t.minus_zero), c"T.Constant(-1.0 * 0.0).Is(T.MinusZero)");
        check!(self.t.constant(f64::INFINITY).is(self.t.plain_number), c"T.Constant(V8_INFINITY).Is(T.PlainNumber)");
        check!(!self.t.constant(f64::INFINITY).is(self.t.integral32), c"!T.Constant(V8_INFINITY).Is(T.Integral32)");
        check!(self.t.constant(-f64::INFINITY).is(self.t.plain_number), c"T.Constant(-V8_INFINITY).Is(T.PlainNumber)");
        check!(!self.t.constant(-f64::INFINITY).is(self.t.integral32), c"!T.Constant(-V8_INFINITY).Is(T.Integral32)");
        // Typing of Strings
        let s1 = self.t.canonical_handle_handle(fac.new_string_from_ascii_checked(c"a".p(), AllocationType::Young));
        check!(
            self.t.constant_object(Handle::from_handle(s1)).is(self.t.internalized_string),
            c"T.Constant(s1).Is(T.InternalizedString)"
        );
        let s2 = Handle_2::<String>::from_handle(self.t.canonical_handle_handle(fac.new_two_byte_internalized_string(
            Vector::with_data(TWO_BYTE.p().cast(), 1),
            StringHasher::hash_sequential_string::<u16>(
                TWO_BYTE.p().cast(),
                1,
                HashSeed::from_isolate(TestWithNativeContext::isolate(self)),
                Ptr::null(),
            ),
        )));
        check!(
            self.t.constant_object(Handle::from_handle(s2)).is(self.t.internalized_string),
            c"T.Constant(s2).Is(T.InternalizedString)"
        );
        // Typing of special constants
        check!(
            self.t.constant_object(Handle::from_handle(fac.the_hole_value())).equals(self.t.hole),
            c"T.Constant(fac->the_hole_value()).Equals(T.Hole)"
        );
        check!(
            self.t.constant_object(Handle::from_handle(fac.property_cell_hole_value())).equals(self.t.hole),
            c"T.Constant(fac->property_cell_hole_value()).Equals(T.Hole)"
        );
        check!(
            self.t.constant_object(Handle::from_handle(fac.hash_table_hole_value())).equals(self.t.hole),
            c"T.Constant(fac->hash_table_hole_value()).Equals(T.Hole)"
        );
        check!(
            self.t.constant_object(Handle::from_handle(fac.null_value())).equals(self.t.null),
            c"T.Constant(fac->null_value()).Equals(T.Null)"
        );
        check!(
            self.t.constant_object(Handle::from_handle(fac.undefined_value())).equals(self.t.undefined),
            c"T.Constant(fac->undefined_value()).Equals(T.Undefined)"
        );
        check!(
            self.t.constant(fac.minus_zero_value().value()).equals(self.t.minus_zero),
            c"T.Constant(fac->minus_zero_value()->value()).Equals(T.MinusZero)"
        );
        check!(self.t.constant(-0.0).equals(self.t.minus_zero), c"T.Constant(-0.0).Equals(T.MinusZero)");
        check!(
            self.t.constant(fac.nan_value().value()).equals(self.t.nan),
            c"T.Constant(fac->nan_value()->value()).Equals(T.NaN)"
        );
        check!(
            self.t.constant(f64::NAN).equals(self.t.nan),
            c"T.Constant(std::numeric_limits<double>::quiet_NaN()).Equals(T.NaN)"
        );
    }
}

pub static TWO_BYTE: rt::Const<[u16; 1]> = rt::Const::new([0x2603]);

impl TypesTest {
    #[inline]
    pub unsafe fn range(&self) {
        // Constructor
        let begin = self.t.integers.begin();
        let end = self.t.integers.end();
        while !begin.eq(end.p()) {
            let value1 = *begin.deref();
            let begin_2 = self.t.integers.begin();
            let end_2 = self.t.integers.end();
            while !begin_2.eq(end_2.p()) {
                let value2 = *begin_2.deref();
                let mut min = Object::number_value_object(value1.deref_object());
                let mut max = Object::number_value_object(value2.deref_object());
                if min > max {
                    swap_mut(min.p(), max.p());
                }
                let type_ = self.t.range(min, max);
                check!(type_.is_range(), c"type.IsRange()");
                begin_2.inc();
            }
            begin.inc();
        }
        // Range attributes
        let begin_2 = self.t.integers.begin();
        let end_2 = self.t.integers.end();
        while !begin_2.eq(end_2.p()) {
            let value1 = *begin_2.deref();
            let begin_3 = self.t.integers.begin();
            let end_3 = self.t.integers.end();
            while !begin_3.eq(end_3.p()) {
                let value2 = *begin_3.deref();
                let mut min = Object::number_value_object(value1.deref_object());
                let mut max = Object::number_value_object(value2.deref_object());
                if min > max {
                    swap_mut(min.p(), max.p());
                }
                let type_ = self.t.range(min, max);
                check!(min == type_.as_range().min(), c"min == type.AsRange()->Min()");
                check!(max == type_.as_range().max(), c"max == type.AsRange()->Max()");
                begin_3.inc();
            }
            begin_2.inc();
        }
        // Functionality & Injectivity:
        // Range(min1, max1) = Range(min2, max2) <=> min1 = min2 /\ max1 = max2
        let i1 = self.t.integers.begin();
        while !i1.eq(Ptr::to(&mut self.t.integers.end())) {
            let j1 = i1;
            while !j1.eq(Ptr::to(&mut self.t.integers.end())) {
                let i2 = self.t.integers.begin();
                while !i2.eq(Ptr::to(&mut self.t.integers.end())) {
                    let j2 = i2;
                    while !j2.eq(Ptr::to(&mut self.t.integers.end())) {
                        let mut min1 = Object::number_value_object((*i1.deref()).deref_object());
                        let mut max1 = Object::number_value_object((*j1.deref()).deref_object());
                        let mut min2 = Object::number_value_object((*i2.deref()).deref_object());
                        let mut max2 = Object::number_value_object((*j2.deref()).deref_object());
                        if min1 > max1 {
                            swap_mut(min1.p(), max1.p());
                        }
                        if min2 > max2 {
                            swap_mut(min2.p(), max2.p());
                        }
                        let type1 = self.t.range(min1, max1);
                        let type2 = self.t.range(min2, max2);
                        check!(
                            self.equal(type1, type2) == (min1 == min2 && max1 == max2),
                            c"Equal(type1, type2) == (min1 == min2 && max1 == max2)"
                        );
                        j2.inc();
                    }
                    i2.inc();
                }
                j1.inc();
            }
            i1.inc();
        }
    }

    #[inline]
    pub unsafe fn min_max(&self) {
        // If b is regular numeric bitset, then Range(b.min(), b.max()).Is(b).
        // TODO(neis): Need to ignore representation for this to be true.
        // for (Type type : T.types) {
        // if (this->is_bitset(type) && type.Is(T.Number) &&
        // type.Is(T.None) && !type.Is(T.nan)) {
        // Type range = T.Range(
        // isolate->factory()->new_number(type.min()),
        // isolate->factory()->new_number(type.max()));
        // CHECK(range.Is(type));
        // }
        // }

        // If b is regular numeric bitset, then b.min() and b.max() are integers.
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if self.is_bitset(type_) && type_.is(self.t.number) && !type_.is(self.t.nan) {
                check!(
                    is_integer(type_.min()) && is_integer(type_.max()),
                    c"IsInteger(type.Min()) && IsInteger(type.Max())"
                );
            }
        }
        // If b1 and b2 are regular numeric bitsets with b1.Is(b2), then
        // b1.min() >= b2.min() and b1.max() <= b2.max().
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                if self.is_bitset(type1)
                    && type1.is(type2)
                    && type2.is(self.t.number)
                    && !type1.is(self.t.nan)
                    && !type2.is(self.t.nan)
                {
                    check!(type1.min() >= type2.min(), c"type1.Min() >= type2.Min()");
                    check!(type1.max() <= type2.max(), c"type1.Max() <= type2.Max()");
                }
            }
        }
        // lub(Range(x,y)).min() <= x and y <= lub(Range(x,y)).max()
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if type_.is_range() {
                let lub = type_.bitset_lub_for_testing();
                check!(
                    lub.min() <= type_.min() && type_.max() <= lub.max(),
                    c"lub.Min() <= type.Min() && type.Max() <= lub.Max()"
                );
            }
        }
        // Rangification: If T.Is(Range(-inf,+inf)) and T is inhabited, then
        // T.Is(Range(T.min(), T.max())).
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(
                !type_.is(self.t.integer) || type_.is_none() || type_.is(self.t.range(type_.min(), type_.max())),
                c"!type.Is(T.Integer) || type.IsNone() || type.Is(T.Range(type.Min(), type.Max()))"
            );
        }
    }

    #[inline]
    pub unsafe fn bitset_glb(&self) {
        // Lower: (T->bitset_glb()).Is(T)
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let glb = type_.bitset_glb_for_testing();
            check!(glb.is(type_), c"glb.Is(type)");
        }
        // Greatest: If T1.is_bitset() and T1.Is(T2), then T1.Is(T2->bitset_glb())
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let glb2 = type2.bitset_glb_for_testing();
                check!(
                    !self.is_bitset(type1) || !type1.is(type2) || type1.is(glb2),
                    c"!this->IsBitset(type1) || !type1.Is(type2) || type1.Is(glb2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->bitset_glb()).Is(T2->bitset_glb())
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let glb1 = type1.bitset_glb_for_testing();
                let glb2 = type2.bitset_glb_for_testing();
                check!(!type1.is(type2) || glb1.is(glb2), c"!type1.Is(type2) || glb1.Is(glb2)");
            }
        }
    }

    #[inline]
    pub unsafe fn bitset_lub(&self) {
        // Upper: T.Is(T->bitset_lub())
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let lub = type_.bitset_lub_for_testing();
            check!(type_.is(lub), c"type.Is(lub)");
        }
        // Least: If T2.is_bitset() and T1.Is(T2), then (T1->bitset_lub()).Is(T2)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let lub1 = type1.bitset_lub_for_testing();
                check!(
                    !self.is_bitset(type2) || !type1.is(type2) || lub1.is(type2),
                    c"!this->IsBitset(type2) || !type1.Is(type2) || lub1.Is(type2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->bitset_lub()).Is(T2->bitset_lub())
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let lub1 = type1.bitset_lub_for_testing();
                let lub2 = type2.bitset_lub_for_testing();
                check!(!type1.is(type2) || lub1.is(lub2), c"!type1.Is(type2) || lub1.Is(lub2)");
            }
        }
    }

    #[inline]
    pub unsafe fn is1(&self) {
        // Least Element (Bottom): None.Is(T)
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(self.t.none.is(type_), c"T.None.Is(type)");
        }
        // Greatest Element (Top): T.Is(Any)
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(type_.is(self.t.any), c"type.Is(T.Any)");
        }
        // Bottom Uniqueness: T.Is(None) implies T = None
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if type_.is(self.t.none) {
                self.check_equal(type_, self.t.none);
            }
        }
        // Top Uniqueness: Any.Is(T) implies T = Any
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if self.t.any.is(type_) {
                self.check_equal(type_, self.t.any);
            }
        }
        // Reflexivity: T.Is(T)
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(type_.is(type_), c"type.Is(type)");
        }
        // Transitivity: T1.Is(T2) and T2.Is(T3) implies T1.Is(T3)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                for type3 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                    check!(
                        !(type1.is(type2) && type2.is(type3)) || type1.is(type3),
                        c"!(type1.Is(type2) && type2.Is(type3)) || type1.Is(type3)"
                    );
                }
            }
        }
        // Antisymmetry: T1.Is(T2) and T2.Is(T1) iff T1 = T2
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                check!(
                    (type1.is(type2) && type2.is(type1)) == self.equal(type1, type2),
                    c"(type1.Is(type2) && type2.Is(type1)) == Equal(type1, type2)"
                );
            }
        }
        // (In-)Compatibilities.
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                check!(!type1.is(type2) || self.is_bitset(type2) || self.is_union(type2) || self.is_union(type1) || (type1.is_heap_constant() && type2.is_heap_constant()) || (self.is_bitset(type1) && type2.is_range()) || (type1.is_range() && type2.is_range()) || (type1.is_other_number_constant() && type2.is_other_number_constant()) || type1.is_none(), c"!type1.Is(type2) || this->IsBitset(type2) || this->IsUnion(type2) || this->IsUnion(type1) || (type1.IsHeapConstant() && type2.IsHeapConstant()) || (this->IsBitset(type1) && type2.IsRange()) || (type1.IsRange() && type2.IsRange()) || (type1.IsOtherNumberConstant() && type2.IsOtherNumberConstant()) || type1.IsNone()");
            }
        }
    }

    #[inline]
    pub unsafe fn is2(&self) {
        // Range(X1, Y1).Is(Range(X2, Y2)) iff X1 >= X2 /\ Y1 <= Y2
        let i1 = self.t.integers.begin();
        while !i1.eq(Ptr::to(&mut self.t.integers.end())) {
            let j1 = i1;
            while !j1.eq(Ptr::to(&mut self.t.integers.end())) {
                let i2 = self.t.integers.begin();
                while !i2.eq(Ptr::to(&mut self.t.integers.end())) {
                    let j2 = i2;
                    while !j2.eq(Ptr::to(&mut self.t.integers.end())) {
                        let mut min1 = Object::number_value_object((*i1.deref()).deref_object());
                        let mut max1 = Object::number_value_object((*j1.deref()).deref_object());
                        let mut min2 = Object::number_value_object((*i2.deref()).deref_object());
                        let mut max2 = Object::number_value_object((*j2.deref()).deref_object());
                        if min1 > max1 {
                            swap_mut(min1.p(), max1.p());
                        }
                        if min2 > max2 {
                            swap_mut(min2.p(), max2.p());
                        }
                        let type1 = self.t.range(min1, max1);
                        let type2 = self.t.range(min2, max2);
                        check!(
                            type1.is(type2) == (min1 >= min2 && max1 <= max2),
                            c"type1.Is(type2) == (min1 >= min2 && max1 <= max2)"
                        );
                        j2.inc();
                    }
                    i2.inc();
                }
                j1.inc();
            }
            i1.inc();
        }
        // Constant(V1).Is(Constant(V2)) iff V1 = V2
        for value1 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
            for value2 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
                let const_type1 = self.t.constant_object(value1);
                let const_type2 = self.t.constant_object(value2);
                if const_type1.is_other_number_constant() && const_type2.is_other_number_constant() {
                    check!(const_type1.is(const_type2) == (const_type1.as_other_number_constant().value() == const_type2.as_other_number_constant().value()), c"const_type1.Is(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.is_range() && const_type2.is_range() {
                    check!(self.equal(const_type1, const_type2) == (const_type1.as_range().min() == const_type2.as_range().min() && const_type1.as_range().max() == const_type2.as_range().max()), c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if const_type1.is_singleton() && const_type2.is_singleton() {
                    check!(
                        const_type1.is(const_type2) == value1.deref_object().eq(value2.deref_object().base),
                        c"const_type1.Is(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Range-specific subtyping

        // lub(Range(x,y)).Is(T.Union(T.integral32, T.OtherNumber))
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if type_.is_range() {
                let lub = type_.bitset_lub_for_testing();
                check!(lub.is(self.t.plain_number), c"lub.Is(T.PlainNumber)");
            }
        }
        // Subtyping between concrete basic types

        self.check_unordered(self.t.boolean, self.t.null);
        self.check_unordered(self.t.undefined, self.t.null);
        self.check_unordered(self.t.boolean, self.t.undefined);
        self.check_sub(self.t.signed_small, self.t.number);
        self.check_sub(self.t.signed32, self.t.number);
        self.check_sub_or_equal(self.t.signed_small, self.t.signed32);
        self.check_unordered(self.t.signed_small, self.t.minus_zero);
        self.check_unordered(self.t.signed32, self.t.unsigned32);
        self.check_sub(self.t.unique_name, self.t.name);
        self.check_sub(self.t.string, self.t.name);
        self.check_sub(self.t.internalized_string, self.t.string);
        self.check_sub(self.t.internalized_string, self.t.unique_name);
        self.check_sub(self.t.internalized_string, self.t.name);
        self.check_sub(self.t.symbol, self.t.unique_name);
        self.check_sub(self.t.symbol, self.t.name);
        self.check_unordered(self.t.string, self.t.unique_name);
        self.check_unordered(self.t.string, self.t.symbol);
        self.check_unordered(self.t.internalized_string, self.t.symbol);
        self.check_sub(self.t.object, self.t.receiver);
        self.check_sub(self.t.proxy, self.t.receiver);
        self.check_sub(self.t.array, self.t.object);
        self.check_sub(self.t.other_object, self.t.object);
        self.check_sub(self.t.other_undetectable, self.t.object);
        self.check_unordered(self.t.object, self.t.proxy);
        self.check_unordered(self.t.array, self.t.undetectable);
        self.check_unordered(self.t.other_object, self.t.undetectable);
        // Subtyping between concrete structural types

        self.check_sub(self.t.smi_constant, self.t.signed_small);
        self.check_sub(self.t.smi_constant, self.t.signed32);
        self.check_sub(self.t.smi_constant, self.t.number);
        self.check_sub(self.t.object_constant1, self.t.object);
        self.check_sub(self.t.object_constant2, self.t.object);
        self.check_sub(self.t.array_constant, self.t.object);
        self.check_sub(self.t.array_constant, self.t.array);
        self.check_sub(self.t.array_constant, self.t.receiver);
        self.check_sub(self.t.uninitialized_constant, self.t.internal);
        self.check_unordered(self.t.object_constant1, self.t.object_constant2);
        self.check_unordered(self.t.object_constant1, self.t.array_constant);
        self.check_unordered(self.t.uninitialized_constant, self.t.null);
        self.check_unordered(self.t.uninitialized_constant, self.t.undefined);
    }

    #[inline]
    pub unsafe fn maybe(&self) {
        // T.Maybe(Any) iff T inhabited
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(type_.maybe(self.t.any) == !type_.is_none(), c"type.Maybe(T.Any) == !type.IsNone()");
        }
        // T.Maybe(None) never
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(!type_.maybe(self.t.none), c"!type.Maybe(T.None)");
        }
        // Reflexivity upto Inhabitation: T.Maybe(T) iff T inhabited
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            check!(type_.maybe(type_) == !type_.is_none(), c"type.Maybe(type) == !type.IsNone()");
        }
        // Symmetry: T1.Maybe(T2) iff T2.Maybe(T1)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                check!(type1.maybe(type2) == type2.maybe(type1), c"type1.Maybe(type2) == type2.Maybe(type1)");
            }
        }
        // T1.Maybe(T2) implies T1, T2 inhabited
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                check!(
                    !type1.maybe(type2) || (!type1.is_none() && !type2.is_none()),
                    c"!type1.Maybe(type2) || (!type1.IsNone() && !type2.IsNone())"
                );
            }
        }
        // T1.Maybe(T2) implies intersect(T1, T2) inhabited
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let intersect12 = self.t.intersect(type1, type2);
                check!(!type1.maybe(type2) || !intersect12.is_none(), c"!type1.Maybe(type2) || !intersect12.IsNone()");
            }
        }
        // T1.Is(T2) and T1 inhabited implies T1.Maybe(T2)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                check!(
                    !(type1.is(type2) && !type1.is_none()) || type1.maybe(type2),
                    c"!(type1.Is(type2) && !type1.IsNone()) || type1.Maybe(type2)"
                );
            }
        }
        // Constant(V1).Maybe(Constant(V2)) iff V1 = V2
        for value1 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
            for value2 in rt::values(self.t.values.begin_mut().__i, self.t.values.end_mut().__i) {
                let const_type1 = self.t.constant_object(value1);
                let const_type2 = self.t.constant_object(value2);
                if const_type1.is_other_number_constant() && const_type2.is_other_number_constant() {
                    check!(const_type1.maybe(const_type2) == (const_type1.as_other_number_constant().value() == const_type2.as_other_number_constant().value()), c"const_type1.Maybe(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.is_range() && const_type2.is_range() {
                    check!(self.equal(const_type1, const_type2) == (const_type1.as_range().min() == const_type2.as_range().min() && const_type1.as_range().max() == const_type2.as_range().max()), c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if const_type1.is_singleton() && const_type2.is_singleton() {
                    check!(
                        const_type1.maybe(const_type2) == value1.deref_object().eq(value2.deref_object().base),
                        c"const_type1.Maybe(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Basic types
        self.check_disjoint(self.t.boolean, self.t.null);
        self.check_disjoint(self.t.undefined, self.t.null);
        self.check_disjoint(self.t.boolean, self.t.undefined);
        self.check_overlap(self.t.signed_small, self.t.number);
        self.check_overlap(self.t.nan, self.t.number);
        self.check_disjoint(self.t.signed32, self.t.nan);
        self.check_overlap(self.t.unique_name, self.t.name);
        self.check_overlap(self.t.string, self.t.name);
        self.check_overlap(self.t.internalized_string, self.t.string);
        self.check_overlap(self.t.internalized_string, self.t.unique_name);
        self.check_overlap(self.t.internalized_string, self.t.name);
        self.check_overlap(self.t.symbol, self.t.unique_name);
        self.check_overlap(self.t.symbol, self.t.name);
        self.check_overlap(self.t.string, self.t.unique_name);
        self.check_disjoint(self.t.string, self.t.symbol);
        self.check_disjoint(self.t.internalized_string, self.t.symbol);
        self.check_overlap(self.t.object, self.t.receiver);
        self.check_overlap(self.t.other_object, self.t.object);
        self.check_overlap(self.t.proxy, self.t.receiver);
        self.check_disjoint(self.t.object, self.t.proxy);
        // Structural types
        self.check_overlap(self.t.smi_constant, self.t.signed_small);
        self.check_overlap(self.t.smi_constant, self.t.signed32);
        self.check_overlap(self.t.smi_constant, self.t.number);
        self.check_overlap(self.t.object_constant1, self.t.object);
        self.check_overlap(self.t.object_constant2, self.t.object);
        self.check_overlap(self.t.array_constant, self.t.object);
        self.check_overlap(self.t.array_constant, self.t.receiver);
        self.check_overlap(self.t.object_constant1, self.t.object_constant1);
        self.check_disjoint(self.t.object_constant1, self.t.object_constant2);
        self.check_disjoint(self.t.object_constant1, self.t.array_constant);
    }

    #[inline]
    pub unsafe fn union1(&self) {
        // Identity: Union(T, None) = T
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let union_type = self.t.union_(type_, self.t.none);
            self.check_equal(union_type, type_);
        }
        // Domination: Union(T, Any) = Any
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let union_type = self.t.union_(type_, self.t.any);
            self.check_equal(union_type, self.t.any);
        }
        // Idempotence: Union(T, T) = T
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let union_type = self.t.union_(type_, type_);
            self.check_equal(union_type, type_);
        }
        // Commutativity: Union(T1, T2) = Union(T2, T1)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                let union21 = self.t.union_(type2, type1);
                self.check_equal(union12, union21);
            }
        }
        // Associativity: Union(T1, Union(T2, T3)) = Union(Union(T1, T2), T3)
        // This does NOT hold!  For example:
        // (Unsigned32 \/ Range(0,5)) \/ Range(-5,0) = Unsigned32 \/ Range(-5,0)
        // Unsigned32 \/ (Range(0,5) \/ Range(-5,0)) = Unsigned32 \/ Range(-5,5)
        // for (Type type1 : T.types) {
        // for (Type type2 : T.types) {
        // for (Type type3 : T.types) {
        // Type union12 = T.Union(type1, type2);
        // Type union23 = T.Union(type2, type3);
        // Type union1_23 = T.Union(type1, union23);
        // Type union12_3 = T.Union(union12, type3);
        // CheckEqual(union1_23, union12_3);
        // }
        // }
        // }

        // Meet: T1.Is(Union(T1, T2)) and T2.Is(Union(T1, T2))
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                check!(type1.is(union12), c"type1.Is(union12)");
                check!(type2.is(union12), c"type2.Is(union12)");
            }
        }
        // Upper Boundedness: T1.Is(T2) implies Union(T1, T2) = T2
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let union12 = self.t.union_(type1, type2);
                if type1.is(type2) {
                    self.check_equal(union12, type2);
                }
            }
        }
        // Monotonicity: T1.Is(T2) implies Union(T1, T3).Is(Union(T2, T3))
        // This does NOT hold.  For example:
        // Range(-5,-1) <= Signed32
        // Range(-5,-1) \/ Range(1,5) = Range(-5,5) </= Signed32 \/ Range(1,5)
        // for (Type type1 : T.types) {
        // for (Type type2 : T.types) {
        // for (Type type3 : T.types) {
        // Type union13 = T.Union(type1, type3);
        // Type union23 = T.Union(type2, type3);
        // CHECK(!type1.Is(type2) || union13.Is(union23));
        // }
        // }
        // }
    }

    #[inline]
    pub unsafe fn union3(&self) {
        // Monotonicity: T1.Is(T2) or T1.Is(T3) implies T1.Is(Union(T2, T3))
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                for type3 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                    let union23 = self.t.union_(type2, type3);
                    check!(
                        !(type1.is(type2) || type1.is(type3)) || type1.is(union23),
                        c"!(type1.Is(type2) || type1.Is(type3)) || type1.Is(union23)"
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn union4(&self) {
        // Constant-constant
        self.check_sub(self.t.union_(self.t.object_constant1, self.t.object_constant2), self.t.object);
        self.check_overlap(self.t.union_(self.t.object_constant1, self.t.array_constant), self.t.other_object);
        self.check_overlap(self.t.union_(self.t.object_constant1, self.t.array_constant), self.t.other_object);
        self.check_disjoint(self.t.union_(self.t.object_constant1, self.t.array_constant), self.t.number);
        // Bitset-constant
        self.check_sub(
            self.t.union_(self.t.object_constant1, self.t.signed32),
            self.t.union_(self.t.object, self.t.number),
        );
        self.check_sub(self.t.union_(self.t.object_constant1, self.t.other_object), self.t.object);
        self.check_unordered(self.t.union_(self.t.object_constant1, self.t.string), self.t.other_object);
        self.check_overlap(self.t.union_(self.t.object_constant1, self.t.string), self.t.object);
        self.check_disjoint(self.t.union_(self.t.object_constant1, self.t.string), self.t.number);
        // Constant-union
        self.check_equal(
            self.t.union_(self.t.object_constant1, self.t.union_(self.t.object_constant1, self.t.object_constant2)),
            self.t.union_(self.t.object_constant2, self.t.object_constant1),
        );
        self.check_equal(
            self.t.union_(self.t.union_(self.t.array_constant, self.t.object_constant2), self.t.object_constant1),
            self.t.union_(self.t.object_constant2, self.t.union_(self.t.array_constant, self.t.object_constant1)),
        );
        // Union-union
        self.check_equal(
            self.t.union_(
                self.t.union_(self.t.object_constant2, self.t.object_constant1),
                self.t.union_(self.t.object_constant1, self.t.object_constant2),
            ),
            self.t.union_(self.t.object_constant2, self.t.object_constant1),
        );
    }

    #[inline]
    pub unsafe fn intersect(&self) {
        // Identity: intersect(T, Any) = T
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let intersect_type = self.t.intersect(type_, self.t.any);
            self.check_equal(intersect_type, type_);
        }
        // Domination: intersect(T, None) = None
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let intersect_type = self.t.intersect(type_, self.t.none);
            self.check_equal(intersect_type, self.t.none);
        }
        // Idempotence: intersect(T, T) = T
        for type_ in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let intersect_type = self.t.intersect(type_, type_);
            self.check_equal(intersect_type, type_);
        }
        // Commutativity: intersect(T1, T2) = intersect(T2, T1)
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let intersect12 = self.t.intersect(type1, type2);
                let intersect21 = self.t.intersect(type2, type1);
                self.check_equal(intersect12, intersect21);
            }
        }
        // Lower Boundedness: T1.Is(T2) implies intersect(T1, T2) = T1
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                let intersect12 = self.t.intersect(type1, type2);
                if type1.is(type2) {
                    self.check_equal(intersect12, type1);
                }
            }
        }
        // Monotonicity: T1.Is(T2) and T1.Is(T3) implies T1.Is(intersect(T2, T3))
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(self)));
            for type2 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                for type3 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
                    let intersect23 = self.t.intersect(type2, type3);
                    check!(
                        !(type1.is(type2) && type1.is(type3)) || type1.is(intersect23),
                        c"!(type1.Is(type2) && type1.Is(type3)) || type1.Is(intersect23)"
                    );
                }
            }
        }
        // Constant-union
        self.check_equal(
            self.t.intersect(self.t.object_constant1, self.t.union_(self.t.object_constant1, self.t.object_constant2)),
            self.t.object_constant1,
        );
        self.check_equal(
            self.t.intersect(self.t.smi_constant, self.t.union_(self.t.number, self.t.object_constant2)),
            self.t.smi_constant,
        );
        // Union-union
        self.check_equal(
            self.t.intersect(
                self.t.union_(self.t.object_constant2, self.t.object_constant1),
                self.t.union_(self.t.object_constant1, self.t.object_constant2),
            ),
            self.t.union_(self.t.object_constant2, self.t.object_constant1),
        );
    }

    #[inline]
    pub unsafe fn get_range(&self) {
        // get_range(Range(a, b)) = Range(a, b).
        for type1 in rt::values(self.t.types.begin_mut().__i, self.t.types.end_mut().__i) {
            if type1.is_range() {
                let range = type1.get_range().as_range();
                check!(type1.min() == range.min(), c"type1.Min() == range->Min()");
                check!(type1.max() == range.max(), c"type1.Max() == range->Max()");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestVtable {
    pub destroy: unsafe fn(*mut TypesTest),
    pub delete: unsafe fn(*mut TypesTest),
    pub set_up: unsafe fn(*mut TypesTest),
    pub tear_down: unsafe fn(*mut TypesTest),
    pub test_body: unsafe fn(*mut TypesTest),
    pub setup: unsafe fn(*mut TypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TypesTestVtable {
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
pub struct TypesTestIsSomeTypeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestIsSomeTypeTest, base: TypesTest);

impl TypesTestIsSomeTypeTest {
    pub unsafe fn test_body(&self) { self.is_some_type(); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsSomeType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    938,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                938,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                938,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestIsSomeTypeTest>(TestFactoryImpl::<
                    TypesTestIsSomeTypeTest,
                >::new_types_test_is_some_type_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestIsSomeTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_IS_SOME_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIsSomeTypeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestIsSomeTypeTest),
    pub delete: unsafe fn(*mut TypesTestIsSomeTypeTest),
    pub set_up: unsafe fn(*mut TypesTestIsSomeTypeTest),
    pub tear_down: unsafe fn(*mut TypesTestIsSomeTypeTest),
    pub test_body: unsafe fn(*mut TypesTestIsSomeTypeTest),
    pub setup: unsafe fn(*mut TypesTestIsSomeTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_IS_SOME_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestIsSomeTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestIsSomeTypeTestVtable {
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
pub struct TypesTestBitsetTypeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestBitsetTypeTest, base: TypesTest);

impl TypesTestBitsetTypeTest {
    pub unsafe fn test_body(&self) { self.bitset(); }
}

pub static TYPES_TEST_BITSET_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_type_test_test_info() {
    *TYPES_TEST_BITSET_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitsetType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    939,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                939,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                939,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestBitsetTypeTest>(TestFactoryImpl::<
                    TypesTestBitsetTypeTest,
                >::new_types_test_bitset_type_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestBitsetTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_BITSET_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetTypeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestBitsetTypeTest),
    pub delete: unsafe fn(*mut TypesTestBitsetTypeTest),
    pub set_up: unsafe fn(*mut TypesTestBitsetTypeTest),
    pub tear_down: unsafe fn(*mut TypesTestBitsetTypeTest),
    pub test_body: unsafe fn(*mut TypesTestBitsetTypeTest),
    pub setup: unsafe fn(*mut TypesTestBitsetTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_BITSET_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestBitsetTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestBitsetTypeTestVtable {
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
pub struct TypesTestConstantTypeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestConstantTypeTest, base: TypesTest);

impl TypesTestConstantTypeTest {
    pub unsafe fn test_body(&self) { self.constant(); }
}

pub static TYPES_TEST_CONSTANT_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_constant_type_test_test_info() {
    *TYPES_TEST_CONSTANT_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstantType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    940,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                940,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                940,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestConstantTypeTest>(
                    TestFactoryImpl::<TypesTestConstantTypeTest>::new_types_test_constant_type_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestConstantTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_CONSTANT_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestConstantTypeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestConstantTypeTest),
    pub delete: unsafe fn(*mut TypesTestConstantTypeTest),
    pub set_up: unsafe fn(*mut TypesTestConstantTypeTest),
    pub tear_down: unsafe fn(*mut TypesTestConstantTypeTest),
    pub test_body: unsafe fn(*mut TypesTestConstantTypeTest),
    pub setup: unsafe fn(*mut TypesTestConstantTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_CONSTANT_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestConstantTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestConstantTypeTestVtable {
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
pub struct TypesTestRangeTypeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestRangeTypeTest, base: TypesTest);

impl TypesTestRangeTypeTest {
    pub unsafe fn test_body(&self) { self.range(); }
}

pub static TYPES_TEST_RANGE_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_range_type_test_test_info() {
    *TYPES_TEST_RANGE_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RangeType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    941,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                941,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                941,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestRangeTypeTest>(TestFactoryImpl::<
                    TypesTestRangeTypeTest,
                >::new_types_test_range_type_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestRangeTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_RANGE_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestRangeTypeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestRangeTypeTest),
    pub delete: unsafe fn(*mut TypesTestRangeTypeTest),
    pub set_up: unsafe fn(*mut TypesTestRangeTypeTest),
    pub tear_down: unsafe fn(*mut TypesTestRangeTypeTest),
    pub test_body: unsafe fn(*mut TypesTestRangeTypeTest),
    pub setup: unsafe fn(*mut TypesTestRangeTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_RANGE_TYPE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestRangeTypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestRangeTypeTestVtable {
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
pub struct TypesTestMinMaxTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestMinMaxTest, base: TypesTest);

impl TypesTestMinMaxTest {
    pub unsafe fn test_body(&self) { self.min_max(); }
}

pub static TYPES_TEST_MIN_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_min_max_test_test_info() {
    *TYPES_TEST_MIN_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MinMax".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    942,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                942,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                942,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestMinMaxTest>(
                    TestFactoryImpl::<TypesTestMinMaxTest>::new_types_test_min_max_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestMinMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_MIN_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestMinMaxTestVtable {
    pub destroy: unsafe fn(*mut TypesTestMinMaxTest),
    pub delete: unsafe fn(*mut TypesTestMinMaxTest),
    pub set_up: unsafe fn(*mut TypesTestMinMaxTest),
    pub tear_down: unsafe fn(*mut TypesTestMinMaxTest),
    pub test_body: unsafe fn(*mut TypesTestMinMaxTest),
    pub setup: unsafe fn(*mut TypesTestMinMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_MIN_MAX_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestMinMaxTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestMinMaxTestVtable {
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
pub struct TypesTestBitsetGlbTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestBitsetGlbTest, base: TypesTest);

impl TypesTestBitsetGlbTest {
    pub unsafe fn test_body(&self) { self.bitset_glb(); }
}

pub static TYPES_TEST_BITSET_GLB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_glb_test_test_info() {
    *TYPES_TEST_BITSET_GLB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitsetGlb".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    943,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                943,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                943,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestBitsetGlbTest>(TestFactoryImpl::<
                    TypesTestBitsetGlbTest,
                >::new_types_test_bitset_glb_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestBitsetGlbTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_BITSET_GLB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetGlbTestVtable {
    pub destroy: unsafe fn(*mut TypesTestBitsetGlbTest),
    pub delete: unsafe fn(*mut TypesTestBitsetGlbTest),
    pub set_up: unsafe fn(*mut TypesTestBitsetGlbTest),
    pub tear_down: unsafe fn(*mut TypesTestBitsetGlbTest),
    pub test_body: unsafe fn(*mut TypesTestBitsetGlbTest),
    pub setup: unsafe fn(*mut TypesTestBitsetGlbTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_BITSET_GLB_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestBitsetGlbTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestBitsetGlbTestVtable {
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
pub struct TypesTestBitsetLubTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestBitsetLubTest, base: TypesTest);

impl TypesTestBitsetLubTest {
    pub unsafe fn test_body(&self) { self.bitset_lub(); }
}

pub static TYPES_TEST_BITSET_LUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_lub_test_test_info() {
    *TYPES_TEST_BITSET_LUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitsetLub".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    944,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                944,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                944,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestBitsetLubTest>(TestFactoryImpl::<
                    TypesTestBitsetLubTest,
                >::new_types_test_bitset_lub_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestBitsetLubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_BITSET_LUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetLubTestVtable {
    pub destroy: unsafe fn(*mut TypesTestBitsetLubTest),
    pub delete: unsafe fn(*mut TypesTestBitsetLubTest),
    pub set_up: unsafe fn(*mut TypesTestBitsetLubTest),
    pub tear_down: unsafe fn(*mut TypesTestBitsetLubTest),
    pub test_body: unsafe fn(*mut TypesTestBitsetLubTest),
    pub setup: unsafe fn(*mut TypesTestBitsetLubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_BITSET_LUB_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestBitsetLubTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestBitsetLubTestVtable {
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
pub struct TypesTestIs1Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestIs1Test, base: TypesTest);

impl TypesTestIs1Test {
    pub unsafe fn test_body(&self) { self.is1(); }
}

pub static TYPES_TEST_IS1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_is1_test_test_info() {
    *TYPES_TEST_IS1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Is1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    945,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                945,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                945,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestIs1Test>(
                    TestFactoryImpl::<TypesTestIs1Test>::new_types_test_is1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestIs1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_IS1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIs1TestVtable {
    pub destroy: unsafe fn(*mut TypesTestIs1Test),
    pub delete: unsafe fn(*mut TypesTestIs1Test),
    pub set_up: unsafe fn(*mut TypesTestIs1Test),
    pub tear_down: unsafe fn(*mut TypesTestIs1Test),
    pub test_body: unsafe fn(*mut TypesTestIs1Test),
    pub setup: unsafe fn(*mut TypesTestIs1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_IS1_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestIs1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestIs1TestVtable {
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
pub struct TypesTestIs2Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestIs2Test, base: TypesTest);

impl TypesTestIs2Test {
    pub unsafe fn test_body(&self) { self.is2(); }
}

pub static TYPES_TEST_IS2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_is2_test_test_info() {
    *TYPES_TEST_IS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Is2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    946,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                946,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                946,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestIs2Test>(
                    TestFactoryImpl::<TypesTestIs2Test>::new_types_test_is2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestIs2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_IS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIs2TestVtable {
    pub destroy: unsafe fn(*mut TypesTestIs2Test),
    pub delete: unsafe fn(*mut TypesTestIs2Test),
    pub set_up: unsafe fn(*mut TypesTestIs2Test),
    pub tear_down: unsafe fn(*mut TypesTestIs2Test),
    pub test_body: unsafe fn(*mut TypesTestIs2Test),
    pub setup: unsafe fn(*mut TypesTestIs2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_IS2_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestIs2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestIs2TestVtable {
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
pub struct TypesTestMaybeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestMaybeTest, base: TypesTest);

impl TypesTestMaybeTest {
    pub unsafe fn test_body(&self) { self.maybe(); }
}

pub static TYPES_TEST_MAYBE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_maybe_test_test_info() {
    *TYPES_TEST_MAYBE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Maybe".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    947,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                947,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                947,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestMaybeTest>(
                    TestFactoryImpl::<TypesTestMaybeTest>::new_types_test_maybe_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestMaybeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_MAYBE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestMaybeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestMaybeTest),
    pub delete: unsafe fn(*mut TypesTestMaybeTest),
    pub set_up: unsafe fn(*mut TypesTestMaybeTest),
    pub tear_down: unsafe fn(*mut TypesTestMaybeTest),
    pub test_body: unsafe fn(*mut TypesTestMaybeTest),
    pub setup: unsafe fn(*mut TypesTestMaybeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_MAYBE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestMaybeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestMaybeTestVtable {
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
pub struct TypesTestUnion1Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestUnion1Test, base: TypesTest);

impl TypesTestUnion1Test {
    pub unsafe fn test_body(&self) { self.union1(); }
}

pub static TYPES_TEST_UNION1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_union1_test_test_info() {
    *TYPES_TEST_UNION1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    948,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                948,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                948,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestUnion1Test>(
                    TestFactoryImpl::<TypesTestUnion1Test>::new_types_test_union1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestUnion1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_UNION1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion1TestVtable {
    pub destroy: unsafe fn(*mut TypesTestUnion1Test),
    pub delete: unsafe fn(*mut TypesTestUnion1Test),
    pub set_up: unsafe fn(*mut TypesTestUnion1Test),
    pub tear_down: unsafe fn(*mut TypesTestUnion1Test),
    pub test_body: unsafe fn(*mut TypesTestUnion1Test),
    pub setup: unsafe fn(*mut TypesTestUnion1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_UNION1_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestUnion1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestUnion1TestVtable {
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
pub struct TypesTestUnion2Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestUnion2Test, base: TypesTest);

impl TypesTestUnion2Test {
    pub unsafe fn test_body(&self) {}
}

pub static TYPES_TEST_UNION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_union2_test_test_info() {
    *TYPES_TEST_UNION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    949,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                949,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                949,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestUnion2Test>(
                    TestFactoryImpl::<TypesTestUnion2Test>::new_types_test_union2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestUnion2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_UNION2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion2TestVtable {
    pub destroy: unsafe fn(*mut TypesTestUnion2Test),
    pub delete: unsafe fn(*mut TypesTestUnion2Test),
    pub set_up: unsafe fn(*mut TypesTestUnion2Test),
    pub tear_down: unsafe fn(*mut TypesTestUnion2Test),
    pub test_body: unsafe fn(*mut TypesTestUnion2Test),
    pub setup: unsafe fn(*mut TypesTestUnion2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_UNION2_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestUnion2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestUnion2TestVtable {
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
pub struct TypesTestUnion3Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestUnion3Test, base: TypesTest);

impl TypesTestUnion3Test {
    pub unsafe fn test_body(&self) { self.union3(); }
}

pub static TYPES_TEST_UNION3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_union3_test_test_info() {
    *TYPES_TEST_UNION3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    950,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                950,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                950,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestUnion3Test>(
                    TestFactoryImpl::<TypesTestUnion3Test>::new_types_test_union3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestUnion3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_UNION3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion3TestVtable {
    pub destroy: unsafe fn(*mut TypesTestUnion3Test),
    pub delete: unsafe fn(*mut TypesTestUnion3Test),
    pub set_up: unsafe fn(*mut TypesTestUnion3Test),
    pub tear_down: unsafe fn(*mut TypesTestUnion3Test),
    pub test_body: unsafe fn(*mut TypesTestUnion3Test),
    pub setup: unsafe fn(*mut TypesTestUnion3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_UNION3_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestUnion3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestUnion3TestVtable {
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
pub struct TypesTestUnion4Test {
    pub base: TypesTest,
}

rt::derives!(TypesTestUnion4Test, base: TypesTest);

impl TypesTestUnion4Test {
    pub unsafe fn test_body(&self) { self.union4(); }
}

pub static TYPES_TEST_UNION4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_union4_test_test_info() {
    *TYPES_TEST_UNION4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union4".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    951,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                951,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                951,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestUnion4Test>(
                    TestFactoryImpl::<TypesTestUnion4Test>::new_types_test_union4_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestUnion4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_UNION4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion4TestVtable {
    pub destroy: unsafe fn(*mut TypesTestUnion4Test),
    pub delete: unsafe fn(*mut TypesTestUnion4Test),
    pub set_up: unsafe fn(*mut TypesTestUnion4Test),
    pub tear_down: unsafe fn(*mut TypesTestUnion4Test),
    pub test_body: unsafe fn(*mut TypesTestUnion4Test),
    pub setup: unsafe fn(*mut TypesTestUnion4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_UNION4_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestUnion4TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestUnion4TestVtable {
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
pub struct TypesTestIntersectTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestIntersectTest, base: TypesTest);

impl TypesTestIntersectTest {
    pub unsafe fn test_body(&self) { self.intersect(); }
}

pub static TYPES_TEST_INTERSECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_intersect_test_test_info() {
    *TYPES_TEST_INTERSECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Intersect".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    952,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                952,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                952,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestIntersectTest>(TestFactoryImpl::<
                    TypesTestIntersectTest,
                >::new_types_test_intersect_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestIntersectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_INTERSECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIntersectTestVtable {
    pub destroy: unsafe fn(*mut TypesTestIntersectTest),
    pub delete: unsafe fn(*mut TypesTestIntersectTest),
    pub set_up: unsafe fn(*mut TypesTestIntersectTest),
    pub tear_down: unsafe fn(*mut TypesTestIntersectTest),
    pub test_body: unsafe fn(*mut TypesTestIntersectTest),
    pub setup: unsafe fn(*mut TypesTestIntersectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_INTERSECT_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestIntersectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestIntersectTestVtable {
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
pub struct TypesTestDistributivityTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestDistributivityTest, base: TypesTest);

impl TypesTestDistributivityTest {
    pub unsafe fn test_body(&self) {}
}

pub static TYPES_TEST_DISTRIBUTIVITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_distributivity_test_test_info() {
    *TYPES_TEST_DISTRIBUTIVITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Distributivity".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    953,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                953,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                953,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestDistributivityTest>(
                    TestFactoryImpl::<TypesTestDistributivityTest>::new_types_test_distributivity_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestDistributivityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_DISTRIBUTIVITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestDistributivityTestVtable {
    pub destroy: unsafe fn(*mut TypesTestDistributivityTest),
    pub delete: unsafe fn(*mut TypesTestDistributivityTest),
    pub set_up: unsafe fn(*mut TypesTestDistributivityTest),
    pub tear_down: unsafe fn(*mut TypesTestDistributivityTest),
    pub test_body: unsafe fn(*mut TypesTestDistributivityTest),
    pub setup: unsafe fn(*mut TypesTestDistributivityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_DISTRIBUTIVITY_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestDistributivityTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestDistributivityTestVtable {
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
pub struct TypesTestGetRangeTest {
    pub base: TypesTest,
}

rt::derives!(TypesTestGetRangeTest, base: TypesTest);

impl TypesTestGetRangeTest {
    pub unsafe fn test_body(&self) { self.get_range(); }
}

pub static TYPES_TEST_GET_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_types_test_get_range_test_test_info() {
    *TYPES_TEST_GET_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TypesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetRange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/types-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    954,
                ))
                .0,
            ),
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                954,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".p(),
                954,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTypesTestGetRangeTest>(TestFactoryImpl::<
                    TypesTestGetRangeTest,
                >::new_types_test_get_range_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TypesTestGetRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPES_TEST_GET_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypesTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestGetRangeTestVtable {
    pub destroy: unsafe fn(*mut TypesTestGetRangeTest),
    pub delete: unsafe fn(*mut TypesTestGetRangeTest),
    pub set_up: unsafe fn(*mut TypesTestGetRangeTest),
    pub tear_down: unsafe fn(*mut TypesTestGetRangeTest),
    pub test_body: unsafe fn(*mut TypesTestGetRangeTest),
    pub setup: unsafe fn(*mut TypesTestGetRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TYPES_TEST_GET_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<TypesTestGetRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypesTestGetRangeTestVtable {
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
