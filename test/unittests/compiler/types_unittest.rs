// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/types-unittest.cc

use crate::include::v8_internal::{
    WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter, smi_values_are31_bits, smi_values_are32_bits,
};
use crate::lib::memory::{
    UniquePtrTypesTestBitsetGlbTest, UniquePtrTypesTestBitsetLubTest, UniquePtrTypesTestBitsetTypeTest,
    UniquePtrTypesTestConstantTypeTest, UniquePtrTypesTestDistributivityTest, UniquePtrTypesTestGetRangeTest,
    UniquePtrTypesTestIntersectTest, UniquePtrTypesTestIs1Test, UniquePtrTypesTestIs2Test,
    UniquePtrTypesTestIsSomeTypeTest, UniquePtrTypesTestMaybeTest, UniquePtrTypesTestMinMaxTest,
    UniquePtrTypesTestRangeTypeTest, UniquePtrTypesTestUnion1Test, UniquePtrTypesTestUnion2Test,
    UniquePtrTypesTestUnion3Test, UniquePtrTypesTestUnion4Test, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::utility::swap_ref;
use crate::lib::vector::{VectorObjectHandleAllocator, VectorTypeAllocator};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::turbofan_types::{HeapConstantType, RangeType, Type, UnionType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandleVector, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_heap_number;
use crate::src::objects::hole::{HashTableHole, PropertyCellHole, TheHole};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::strings::string_hasher::StringHasher;
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_types_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Testing auxiliaries (breaking the Type abstraction).

pub unsafe fn is_integer(x: f64) -> bool {
    // Allows for infinities.
    rt::math::nearbyint(x) == x && !is_minus_zero(x)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
    pub t: Types,
}

impl TypesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
        Types::destroy(&raw mut (*this).t);
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
        Types::construct(
            &raw mut (*this).t,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            Isolate::random_number_generator(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )),
        );
    }

    #[inline]
    pub unsafe fn is_bitset(this: *mut Self, type_: Type) -> bool { type_.is_bitset() }

    #[inline]
    pub unsafe fn is_union(this: *mut Self, mut type_: Type) -> bool { Type::is_union_for_testing(&raw mut type_) }

    #[inline]
    pub unsafe fn as_bitset(this: *mut Self, mut type_: Type) -> usize { Type::as_bitset_for_testing(&raw mut type_) }

    #[inline]
    pub unsafe fn as_union(this: *mut Self, mut type_: Type) -> *const UnionType {
        Type::as_union_for_testing(&raw mut type_)
    }

    #[inline]
    pub unsafe fn equal(this: *mut Self, type1: Type, type2: Type) -> bool {
        Type::equals(&raw const type1, type2)
            && Self::is_bitset(this, type1) == Self::is_bitset(this, type2)
            && Self::is_union(this, type1) == Self::is_union(this, type2)
            && Type::num_constants(&raw const type1) == Type::num_constants(&raw const type2)
            && (!Self::is_bitset(this, type1) || Self::as_bitset(this, type1) == Self::as_bitset(this, type2))
            && (!Self::is_union(this, type1)
                || (*Self::as_union(this, type1)).base.length_for_testing()
                    == (*Self::as_union(this, type2)).base.length_for_testing())
    }

    #[inline]
    pub unsafe fn check_equal(this: *mut Self, type1: Type, type2: Type) {
        check!(Self::equal(this, type1, type2), c"Equal(type1, type2)");
    }

    #[inline]
    pub unsafe fn check_sub(this: *mut Self, type1: Type, type2: Type) {
        check!(Type::is(&raw const type1, type2), c"type1.Is(type2)");
        check!(!Type::is(&raw const type2, type1), c"!type2.Is(type1)");
        if Self::is_bitset(this, type1) && Self::is_bitset(this, type2) {
            check!(
                Self::as_bitset(this, type1) != Self::as_bitset(this, type2),
                c"this->AsBitset(type1) != this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn check_sub_or_equal(this: *mut Self, type1: Type, type2: Type) {
        check!(Type::is(&raw const type1, type2), c"type1.Is(type2)");
        if Self::is_bitset(this, type1) && Self::is_bitset(this, type2) {
            check!(
                (Self::as_bitset(this, type1) | Self::as_bitset(this, type2)) == Self::as_bitset(this, type2),
                c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn check_unordered(this: *mut Self, type1: Type, type2: Type) {
        check!(!Type::is(&raw const type1, type2), c"!type1.Is(type2)");
        check!(!Type::is(&raw const type2, type1), c"!type2.Is(type1)");
        if Self::is_bitset(this, type1) && Self::is_bitset(this, type2) {
            check!(
                Self::as_bitset(this, type1) != Self::as_bitset(this, type2),
                c"this->AsBitset(type1) != this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn check_overlap(this: *mut Self, type1: Type, type2: Type) {
        check!(Type::maybe(&raw const type1, type2), c"type1.Maybe(type2)");
        check!(Type::maybe(&raw const type2, type1), c"type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn check_disjoint(this: *mut Self, type1: Type, type2: Type) {
        check!(!Type::is(&raw const type1, type2), c"!type1.Is(type2)");
        check!(!Type::is(&raw const type2, type1), c"!type2.Is(type1)");
        check!(!Type::maybe(&raw const type1, type2), c"!type1.Maybe(type2)");
        check!(!Type::maybe(&raw const type2, type1), c"!type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn is_some_type(this: *mut Self) {
        for t in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check_eq!(1, Self::is_bitset(this, t) as i32 + t.is_heap_constant() as i32 + t.is_range() as i32 + t.is_other_number_constant() as i32 + Self::is_union(this, t) as i32, c"1 == this->IsBitset(t) + t.IsHeapConstant() + t.IsRange() + t.IsOtherNumberConstant() + this->IsUnion(t)");
        }
    }

    #[inline]
    pub unsafe fn bitset(this: *mut Self) {
        // None and Any are bitsets.
        check!(Self::is_bitset(this, (*this).t.none), c"this->IsBitset(T.None)");
        check!(Self::is_bitset(this, (*this).t.any), c"this->IsBitset(T.Any)");
        check!(0 == Self::as_bitset(this, (*this).t.none), c"bitset(0) == this->AsBitset(T.None)");
        check!(
            0xFFFFFFFFFFFFFFFE == Self::as_bitset(this, (*this).t.any),
            c"bitset(0xFFFFFFFFFFFFFFFEu) == this->AsBitset(T.Any)"
        );
        // Union(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                check!(
                    !(Self::is_bitset(this, type1) && Self::is_bitset(this, type2)) || Self::is_bitset(this, union12),
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // intersect(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let intersect12 = Types::intersect(&raw mut (*this).t, type1, type2);
                check!(
                    !(Self::is_bitset(this, type1) && Self::is_bitset(this, type2))
                        || Self::is_bitset(this, intersect12),
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(intersect12)"
                );
            }
        }
        // Union(T1, T2) is bitset if T2 is bitset and T1.Is(T2)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                check!(
                    !(Self::is_bitset(this, type2) && Type::is(&raw const type1, type2))
                        || Self::is_bitset(this, union12),
                    c"!(this->IsBitset(type2) && type1.Is(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // Union(T1, T2) is bitwise disjunction for bitsets T1,T2
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                if Self::is_bitset(this, type1) && Self::is_bitset(this, type2) {
                    check!(
                        (Self::as_bitset(this, type1) | Self::as_bitset(this, type2)) == Self::as_bitset(this, union12),
                        c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(union12)"
                    );
                }
            }
        }
        // intersect(T1, T2) is bitwise conjunction for bitsets T1,T2 (modulo None)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                if Self::is_bitset(this, type1) && Self::is_bitset(this, type2) {
                    let intersect12 = Types::intersect(&raw mut (*this).t, type1, type2);
                    let bits = Self::as_bitset(this, type1) & Self::as_bitset(this, type2);
                    check!(bits == Self::as_bitset(this, intersect12), c"bits == this->AsBitset(intersect12)");
                }
            }
        }
    }

    #[inline]
    pub unsafe fn constant(this: *mut Self) {
        // Constructor
        for value in rt::values(
            VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
            VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
        ) {
            let type_ = Types::constant_object(&raw mut (*this).t, value);
            check!(
                type_.is_bitset() || type_.is_heap_constant() || type_.is_other_number_constant() || type_.is_range(),
                c"type.IsBitset() || type.IsHeapConstant() || type.IsOtherNumberConstant() || type.IsRange()"
            );
        }
        // Value attribute
        for value in rt::values(
            VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
            VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
        ) {
            let type_ = Types::constant_object(&raw mut (*this).t, value);
            if type_.is_heap_constant() {
                check!(
                    value.base.address()
                        == HeapConstantType::value(Type::as_heap_constant(&raw const type_)).base.address(),
                    c"value.address() == type.AsHeapConstant()->Value().address()"
                );
            } else if type_.is_other_number_constant() {
                check!(is_heap_number(value.deref_object()), c"IsHeapNumber(*value)");
                check!(
                    Object::number_value_object(value.deref_object())
                        == (*Type::as_other_number_constant(&raw const type_)).value(),
                    c"Object::NumberValue(*value) == type.AsOtherNumberConstant()->Value()"
                );
            } else if type_.is_range() {
                check!(type_.is_range(), c"type.IsRange()");
                let v = Object::number_value_object(value.deref_object());
                check!(
                    v == RangeType::min(Type::as_range(&raw const type_))
                        && v == RangeType::max(Type::as_range(&raw const type_)),
                    c"v == type.AsRange()->Min() && v == type.AsRange()->Max()"
                );
            } else {
                check!(
                    Type::is_singleton(&raw const type_)
                        || Type::is(&raw const type_, Type::hole())
                        || Type::is(&raw const type_, Type::string()),
                    c"type.IsSingleton() || type.Is(Type::Hole()) || type.Is(Type::String())"
                );
            }
        }
        // Functionality & Injectivity: Constant(V1) = Constant(V2) iff V1 = V2
        for value1 in rt::values(
            VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
            VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
        ) {
            for value2 in rt::values(
                VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
                VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
            ) {
                let type1 = Types::constant_object(&raw mut (*this).t, value1);
                let type2 = Types::constant_object(&raw mut (*this).t, value2);
                if type1.is_other_number_constant() && type2.is_other_number_constant() {
                    check!(Self::equal(this, type1, type2) == ((*Type::as_other_number_constant(&raw const type1)).value() == (*Type::as_other_number_constant(&raw const type2)).value()), c"Equal(type1, type2) == (type1.AsOtherNumberConstant()->Value() == type2.AsOtherNumberConstant()->Value())");
                } else if type1.is_range() && type2.is_range() {
                    check!(Self::equal(this, type1, type2) == (RangeType::min(Type::as_range(&raw const type1)) == RangeType::min(Type::as_range(&raw const type2)) && RangeType::max(Type::as_range(&raw const type1)) == RangeType::max(Type::as_range(&raw const type2))), c"Equal(type1, type2) == ((type1.AsRange()->Min() == type2.AsRange()->Min()) && (type1.AsRange()->Max() == type2.AsRange()->Max()))");
                } else if Type::is_singleton(&raw const type1) || Type::is_singleton(&raw const type2) {
                    check!(
                        Self::equal(this, type1, type2) == value1.deref_object().base.eq(value2.deref_object().base),
                        c"Equal(type1, type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Typing of numbers
        let fac = Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        ));
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 0.0), (*this).t.unsigned_small),
            c"T.Constant(0).Is(T.UnsignedSmall)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 1.0), (*this).t.unsigned_small),
            c"T.Constant(1).Is(T.UnsignedSmall)"
        );
        check!(
            Type::equals(&Types::constant(&raw mut (*this).t, 42.0), Types::range(&raw mut (*this).t, 42.0, 42.0)),
            c"T.Constant(42).Equals(T.Range(42, 42))"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 1073741823.0), (*this).t.unsigned_small),
            c"T.Constant(0x3FFFFFFF).Is(T.UnsignedSmall)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -1.0), (*this).t.negative31),
            c"T.Constant(-1).Is(T.Negative31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -1073741823.0), (*this).t.negative31),
            c"T.Constant(-0x3FFFFFFF).Is(T.Negative31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -1073741824.0), (*this).t.negative31),
            c"T.Constant(-0x40000000).Is(T.Negative31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 1073741824.0), (*this).t.unsigned31),
            c"T.Constant(0x40000000).Is(T.Unsigned31)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 1073741824.0), (*this).t.unsigned30),
            c"!T.Constant(0x40000000).Is(T.Unsigned30)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 2147483647.0), (*this).t.unsigned31),
            c"T.Constant(0x7FFFFFFF).Is(T.Unsigned31)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 2147483647.0), (*this).t.unsigned30),
            c"!T.Constant(0x7FFFFFFF).Is(T.Unsigned30)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -1073741825.0), (*this).t.negative32),
            c"T.Constant(-0x40000001).Is(T.Negative32)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, -1073741825.0), (*this).t.negative31),
            c"!T.Constant(-0x40000001).Is(T.Negative31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -2147483647.0), (*this).t.negative32),
            c"T.Constant(-0x7FFFFFFF).Is(T.Negative32)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, (-0x7FFFFFFFi32 - 1) as f64), (*this).t.negative31),
            c"!T.Constant(-0x7FFFFFFF - 1).Is(T.Negative31)"
        );
        if smi_values_are31_bits() {
            check!(
                !Type::is(&Types::constant(&raw mut (*this).t, 1073741824.0), (*this).t.unsigned_small),
                c"!T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            check!(
                !Type::is(&Types::constant(&raw mut (*this).t, 2147483647.0), (*this).t.unsigned_small),
                c"!T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            check!(
                !Type::is(&Types::constant(&raw mut (*this).t, -1073741825.0), (*this).t.signed_small),
                c"!T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            check!(
                !Type::is(&Types::constant(&raw mut (*this).t, (-0x7FFFFFFFi32 - 1) as f64), (*this).t.signed_small),
                c"!T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        } else {
            check!(smi_values_are32_bits(), c"SmiValuesAre32Bits()");
            check!(
                Type::is(&Types::constant(&raw mut (*this).t, 1073741824.0), (*this).t.unsigned_small),
                c"T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            check!(
                Type::is(&Types::constant(&raw mut (*this).t, 2147483647.0), (*this).t.unsigned_small),
                c"T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            check!(
                Type::is(&Types::constant(&raw mut (*this).t, -1073741825.0), (*this).t.signed_small),
                c"T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            check!(
                Type::is(&Types::constant(&raw mut (*this).t, (-0x7FFFFFFFi32 - 1) as f64), (*this).t.signed_small),
                c"T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        }
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 2147483648.0), (*this).t.unsigned32),
            c"T.Constant(0x80000000u).Is(T.Unsigned32)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 2147483648.0), (*this).t.unsigned31),
            c"!T.Constant(0x80000000u).Is(T.Unsigned31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 4294967295.0), (*this).t.unsigned32),
            c"T.Constant(0xFFFFFFFFu).Is(T.Unsigned32)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 4294967295.0), (*this).t.unsigned31),
            c"!T.Constant(0xFFFFFFFFu).Is(T.Unsigned31)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 4294967295.0 + 1.0), (*this).t.plain_number),
            c"T.Constant(0xFFFFFFFFu + 1.0).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 4294967295.0 + 1.0), (*this).t.integral32),
            c"!T.Constant(0xFFFFFFFFu + 1.0).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -2147483647.0 - 2.0), (*this).t.plain_number),
            c"T.Constant(-0x7FFFFFFF - 2.0).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, -2147483647.0 - 2.0), (*this).t.integral32),
            c"!T.Constant(-0x7FFFFFFF - 2.0).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 0.1), (*this).t.plain_number),
            c"T.Constant(0.1).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 0.1), (*this).t.integral32),
            c"!T.Constant(0.1).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -10.1), (*this).t.plain_number),
            c"T.Constant(-10.1).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, -10.1), (*this).t.integral32),
            c"!T.Constant(-10.1).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, 10e60), (*this).t.plain_number),
            c"T.Constant(10e60).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, 10e60), (*this).t.integral32),
            c"!T.Constant(10e60).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -1.0 * 0.0), (*this).t.minus_zero),
            c"T.Constant(-1.0 * 0.0).Is(T.MinusZero)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, f64::INFINITY), (*this).t.plain_number),
            c"T.Constant(V8_INFINITY).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, f64::INFINITY), (*this).t.integral32),
            c"!T.Constant(V8_INFINITY).Is(T.Integral32)"
        );
        check!(
            Type::is(&Types::constant(&raw mut (*this).t, -f64::INFINITY), (*this).t.plain_number),
            c"T.Constant(-V8_INFINITY).Is(T.PlainNumber)"
        );
        check!(
            !Type::is(&Types::constant(&raw mut (*this).t, -f64::INFINITY), (*this).t.integral32),
            c"!T.Constant(-V8_INFINITY).Is(T.Integral32)"
        );
        // Typing of Strings
        let s1 = Types::canonical_handle_handle::<String>(
            &raw mut (*this).t,
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                fac as *mut FactoryBase<Factory>,
                c"a".as_ptr(),
                AllocationType::Young,
            ),
        );
        check!(
            Type::is(
                &Types::constant_object(&raw mut (*this).t, Handle::<Object>::from_handle::<String>(s1)),
                (*this).t.internalized_string
            ),
            c"T.Constant(s1).Is(T.InternalizedString)"
        );
        let s2 =
            Handle::<String>::from_handle::<InternalizedString>(Types::canonical_handle_handle::<InternalizedString>(
                &raw mut (*this).t,
                FactoryBase::<Factory>::new_two_byte_internalized_string::<Isolate>(
                    fac as *mut FactoryBase<Factory>,
                    ConstVector::<u16>::with_data(TWO_BYTE.p() as *const u16, 1),
                    StringHasher::hash_sequential_string::<u16>(
                        TWO_BYTE.p() as *const u16,
                        1,
                        HashSeed::from_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext,
                        )),
                        std::ptr::null_mut::<optional<bool>>(),
                    ),
                ),
            ));
        check!(
            Type::is(
                &Types::constant_object(&raw mut (*this).t, Handle::<Object>::from_handle::<String>(s2)),
                (*this).t.internalized_string
            ),
            c"T.Constant(s2).Is(T.InternalizedString)"
        );
        // Typing of special constants
        check!(
            Type::equals(
                &Types::constant_object(
                    &raw mut (*this).t,
                    Handle::<Object>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
                        fac as *mut FactoryBase<Factory>
                    ))
                ),
                (*this).t.hole
            ),
            c"T.Constant(fac->the_hole_value()).Equals(T.Hole)"
        );
        check!(
            Type::equals(
                &Types::constant_object(
                    &raw mut (*this).t,
                    Handle::<Object>::from_handle::<PropertyCellHole>(
                        FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(fac as *mut FactoryBase<Factory>)
                    )
                ),
                (*this).t.hole
            ),
            c"T.Constant(fac->property_cell_hole_value()).Equals(T.Hole)"
        );
        check!(
            Type::equals(
                &Types::constant_object(
                    &raw mut (*this).t,
                    Handle::<Object>::from_handle::<HashTableHole>(FactoryBase::<Factory>::hash_table_hole_value::<
                        Isolate,
                    >(
                        fac as *mut FactoryBase<Factory>
                    ))
                ),
                (*this).t.hole
            ),
            c"T.Constant(fac->hash_table_hole_value()).Equals(T.Hole)"
        );
        check!(
            Type::equals(
                &Types::constant_object(
                    &raw mut (*this).t,
                    Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                        fac as *mut FactoryBase<Factory>
                    ))
                ),
                (*this).t.null
            ),
            c"T.Constant(fac->null_value()).Equals(T.Null)"
        );
        check!(
            Type::equals(
                &Types::constant_object(
                    &raw mut (*this).t,
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        fac as *mut FactoryBase<Factory>
                    ))
                ),
                (*this).t.undefined
            ),
            c"T.Constant(fac->undefined_value()).Equals(T.Undefined)"
        );
        check!(
            Type::equals(
                &Types::constant(
                    &raw mut (*this).t,
                    HeapNumber::value(
                        FactoryBase::<Factory>::minus_zero_value::<Isolate>(fac as *mut FactoryBase<Factory>)
                            .arrow()
                            .arrow()
                    )
                ),
                (*this).t.minus_zero
            ),
            c"T.Constant(fac->minus_zero_value()->value()).Equals(T.MinusZero)"
        );
        check!(
            Type::equals(&Types::constant(&raw mut (*this).t, -0.0), (*this).t.minus_zero),
            c"T.Constant(-0.0).Equals(T.MinusZero)"
        );
        check!(
            Type::equals(
                &Types::constant(
                    &raw mut (*this).t,
                    HeapNumber::value(
                        FactoryBase::<Factory>::nan_value(fac as *mut FactoryBase<Factory>).arrow().arrow()
                    )
                ),
                (*this).t.nan
            ),
            c"T.Constant(fac->nan_value()->value()).Equals(T.NaN)"
        );
        check!(
            Type::equals(&Types::constant(&raw mut (*this).t, f64::NAN), (*this).t.nan),
            c"T.Constant(std::numeric_limits<double>::quiet_NaN()).Equals(T.NaN)"
        );
    }
}

pub static TWO_BYTE: rt::Const<[u16; 1]> = rt::Const::new([0x2603]);

impl TypesTest {
    #[inline]
    pub unsafe fn range(this: *mut Self) {
        // Constructor
        let mut begin = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
        let end = DirectHandleVector::<Object>::end(&raw mut (*this).t.integers);
        while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(&raw const begin, &raw const end) {
            let value1 = *begin.deref();
            let mut begin_2 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
            let end_2 = DirectHandleVector::<Object>::end(&raw mut (*this).t.integers);
            while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(&raw const begin_2, &raw const end_2) {
                let value2 = *begin_2.deref();
                let mut min = Object::number_value_object(value1.deref_object());
                let mut max = Object::number_value_object(value2.deref_object());
                if min > max {
                    swap_ref::<f64>(&raw mut min, &raw mut max);
                }
                let type_ = Types::range(&raw mut (*this).t, min, max);
                check!(type_.is_range(), c"type.IsRange()");
                WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut begin_2);
            }
            WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut begin);
        }
        // Range attributes
        let mut begin_2 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
        let end_2 = DirectHandleVector::<Object>::end(&raw mut (*this).t.integers);
        while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(&raw const begin_2, &raw const end_2) {
            let value1 = *begin_2.deref();
            let mut begin_3 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
            let end_3 = DirectHandleVector::<Object>::end(&raw mut (*this).t.integers);
            while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(&raw const begin_3, &raw const end_3) {
                let value2 = *begin_3.deref();
                let mut min = Object::number_value_object(value1.deref_object());
                let mut max = Object::number_value_object(value2.deref_object());
                if min > max {
                    swap_ref::<f64>(&raw mut min, &raw mut max);
                }
                let type_ = Types::range(&raw mut (*this).t, min, max);
                check!(min == RangeType::min(Type::as_range(&raw const type_)), c"min == type.AsRange()->Min()");
                check!(max == RangeType::max(Type::as_range(&raw const type_)), c"max == type.AsRange()->Max()");
                WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut begin_3);
            }
            WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut begin_2);
        }
        // Functionality & Injectivity:
        // Range(min1, max1) = Range(min2, max2) <=> min1 = min2 /\ max1 = max2
        let mut i1 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
        while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
            &raw const i1,
            &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
        ) {
            let mut j1 = i1;
            while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                &raw const j1,
                &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
            ) {
                let mut i2 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
                while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                    &raw const i2,
                    &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
                ) {
                    let mut j2 = i2;
                    while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                        &raw const j2,
                        &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
                    ) {
                        let mut min1 = Object::number_value_object((*i1.deref()).deref_object());
                        let mut max1 = Object::number_value_object((*j1.deref()).deref_object());
                        let mut min2 = Object::number_value_object((*i2.deref()).deref_object());
                        let mut max2 = Object::number_value_object((*j2.deref()).deref_object());
                        if min1 > max1 {
                            swap_ref::<f64>(&raw mut min1, &raw mut max1);
                        }
                        if min2 > max2 {
                            swap_ref::<f64>(&raw mut min2, &raw mut max2);
                        }
                        let type1 = Types::range(&raw mut (*this).t, min1, max1);
                        let type2 = Types::range(&raw mut (*this).t, min2, max2);
                        check!(
                            Self::equal(this, type1, type2) == (min1 == min2 && max1 == max2),
                            c"Equal(type1, type2) == (min1 == min2 && max1 == max2)"
                        );
                        WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut j2);
                    }
                    WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut i2);
                }
                WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut j1);
            }
            WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut i1);
        }
    }

    #[inline]
    pub unsafe fn min_max(this: *mut Self) {
        // If b is regular numeric bitset, then Range(b.Min(), b.Max()).Is(b).
        // TODO(neis): Need to ignore representation for this to be true.
        // for (Type type : T.types) {
        // if (this->is_bitset(type) && type.Is(T.Number) &&
        // type.Is(T.None) && !type.Is(T.nan)) {
        // Type range = T.Range(
        // isolate->factory()->NewNumber(type.Min()),
        // isolate->factory()->NewNumber(type.Max()));
        // CHECK(range.Is(type));
        // }
        // }

        // If b is regular numeric bitset, then b.Min() and b.Max() are integers.
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if Self::is_bitset(this, type_)
                && Type::is(&raw const type_, (*this).t.number)
                && !Type::is(&raw const type_, (*this).t.nan)
            {
                check!(
                    is_integer(Type::min(&raw const type_)) && is_integer(Type::max(&raw const type_)),
                    c"IsInteger(type.Min()) && IsInteger(type.Max())"
                );
            }
        }
        // If b1 and b2 are regular numeric bitsets with b1.Is(b2), then
        // b1.Min() >= b2.Min() and b1.Max() <= b2.Max().
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                if Self::is_bitset(this, type1)
                    && Type::is(&raw const type1, type2)
                    && Type::is(&raw const type2, (*this).t.number)
                    && !Type::is(&raw const type1, (*this).t.nan)
                    && !Type::is(&raw const type2, (*this).t.nan)
                {
                    check!(Type::min(&raw const type1) >= Type::min(&raw const type2), c"type1.Min() >= type2.Min()");
                    check!(Type::max(&raw const type1) <= Type::max(&raw const type2), c"type1.Max() <= type2.Max()");
                }
            }
        }
        // lub(Range(x,y)).Min() <= x and y <= lub(Range(x,y)).Max()
        for mut type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if type_.is_range() {
                let lub = Type::bitset_lub_for_testing(&raw mut type_);
                check!(
                    Type::min(&raw const lub) <= Type::min(&raw const type_)
                        && Type::max(&raw const type_) <= Type::max(&raw const lub),
                    c"lub.Min() <= type.Min() && type.Max() <= lub.Max()"
                );
            }
        }
        // Rangification: If T.Is(Range(-inf,+inf)) and T is inhabited, then
        // T.Is(Range(T.Min(), T.Max())).
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(
                !Type::is(&raw const type_, (*this).t.integer)
                    || type_.is_none()
                    || Type::is(
                        &raw const type_,
                        Types::range(&raw mut (*this).t, Type::min(&raw const type_), Type::max(&raw const type_))
                    ),
                c"!type.Is(T.Integer) || type.IsNone() || type.Is(T.Range(type.Min(), type.Max()))"
            );
        }
    }

    #[inline]
    pub unsafe fn bitset_glb(this: *mut Self) {
        // Lower: (T->bitset_glb()).Is(T)
        for mut type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let glb = Type::bitset_glb_for_testing(&raw mut type_);
            check!(Type::is(&raw const glb, type_), c"glb.Is(type)");
        }
        // Greatest: If T1.is_bitset() and T1.Is(T2), then T1.Is(T2->bitset_glb())
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for mut type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let glb2 = Type::bitset_glb_for_testing(&raw mut type2);
                check!(
                    !Self::is_bitset(this, type1)
                        || !Type::is(&raw const type1, type2)
                        || Type::is(&raw const type1, glb2),
                    c"!this->IsBitset(type1) || !type1.Is(type2) || type1.Is(glb2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->bitset_glb()).Is(T2->bitset_glb())
        for mut type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for mut type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let glb1 = Type::bitset_glb_for_testing(&raw mut type1);
                let glb2 = Type::bitset_glb_for_testing(&raw mut type2);
                check!(
                    !Type::is(&raw const type1, type2) || Type::is(&raw const glb1, glb2),
                    c"!type1.Is(type2) || glb1.Is(glb2)"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn bitset_lub(this: *mut Self) {
        // Upper: T.Is(T->bitset_lub())
        for mut type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let lub = Type::bitset_lub_for_testing(&raw mut type_);
            check!(Type::is(&raw const type_, lub), c"type.Is(lub)");
        }
        // Least: If T2.is_bitset() and T1.Is(T2), then (T1->bitset_lub()).Is(T2)
        for mut type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let lub1 = Type::bitset_lub_for_testing(&raw mut type1);
                check!(
                    !Self::is_bitset(this, type2)
                        || !Type::is(&raw const type1, type2)
                        || Type::is(&raw const lub1, type2),
                    c"!this->IsBitset(type2) || !type1.Is(type2) || lub1.Is(type2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->bitset_lub()).Is(T2->bitset_lub())
        for mut type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for mut type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let lub1 = Type::bitset_lub_for_testing(&raw mut type1);
                let lub2 = Type::bitset_lub_for_testing(&raw mut type2);
                check!(
                    !Type::is(&raw const type1, type2) || Type::is(&raw const lub1, lub2),
                    c"!type1.Is(type2) || lub1.Is(lub2)"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn is1(this: *mut Self) {
        // Least Element (Bottom): None.Is(T)
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(Type::is(&raw const (*this).t.none, type_), c"T.None.Is(type)");
        }
        // Greatest Element (Top): T.Is(Any)
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(Type::is(&raw const type_, (*this).t.any), c"type.Is(T.Any)");
        }
        // Bottom Uniqueness: T.Is(None) implies T = None
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if Type::is(&raw const type_, (*this).t.none) {
                Self::check_equal(this, type_, (*this).t.none);
            }
        }
        // Top Uniqueness: Any.Is(T) implies T = Any
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if Type::is(&raw const (*this).t.any, type_) {
                Self::check_equal(this, type_, (*this).t.any);
            }
        }
        // Reflexivity: T.Is(T)
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(Type::is(&raw const type_, type_), c"type.Is(type)");
        }
        // Transitivity: T1.Is(T2) and T2.Is(T3) implies T1.Is(T3)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                for type3 in rt::values(
                    VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                    VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
                ) {
                    check!(
                        !(Type::is(&raw const type1, type2) && Type::is(&raw const type2, type3))
                            || Type::is(&raw const type1, type3),
                        c"!(type1.Is(type2) && type2.Is(type3)) || type1.Is(type3)"
                    );
                }
            }
        }
        // Antisymmetry: T1.Is(T2) and T2.Is(T1) iff T1 = T2
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                check!(
                    (Type::is(&raw const type1, type2) && Type::is(&raw const type2, type1))
                        == Self::equal(this, type1, type2),
                    c"(type1.Is(type2) && type2.Is(type1)) == Equal(type1, type2)"
                );
            }
        }
        // (In-)Compatibilities.
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                check!(!Type::is(&raw const type1, type2) || Self::is_bitset(this, type2) || Self::is_union(this, type2) || Self::is_union(this, type1) || (type1.is_heap_constant() && type2.is_heap_constant()) || (Self::is_bitset(this, type1) && type2.is_range()) || (type1.is_range() && type2.is_range()) || (type1.is_other_number_constant() && type2.is_other_number_constant()) || type1.is_none(), c"!type1.Is(type2) || this->IsBitset(type2) || this->IsUnion(type2) || this->IsUnion(type1) || (type1.IsHeapConstant() && type2.IsHeapConstant()) || (this->IsBitset(type1) && type2.IsRange()) || (type1.IsRange() && type2.IsRange()) || (type1.IsOtherNumberConstant() && type2.IsOtherNumberConstant()) || type1.IsNone()");
            }
        }
    }

    #[inline]
    pub unsafe fn is2(this: *mut Self) {
        // Range(X1, Y1).Is(Range(X2, Y2)) iff X1 >= X2 /\ Y1 <= Y2
        let mut i1 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
        while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
            &raw const i1,
            &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
        ) {
            let mut j1 = i1;
            while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                &raw const j1,
                &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
            ) {
                let mut i2 = DirectHandleVector::<Object>::begin(&raw mut (*this).t.integers);
                while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                    &raw const i2,
                    &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
                ) {
                    let mut j2 = i2;
                    while !WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::eq(
                        &raw const j2,
                        &DirectHandleVector::<Object>::end(&raw mut (*this).t.integers),
                    ) {
                        let mut min1 = Object::number_value_object((*i1.deref()).deref_object());
                        let mut max1 = Object::number_value_object((*j1.deref()).deref_object());
                        let mut min2 = Object::number_value_object((*i2.deref()).deref_object());
                        let mut max2 = Object::number_value_object((*j2.deref()).deref_object());
                        if min1 > max1 {
                            swap_ref::<f64>(&raw mut min1, &raw mut max1);
                        }
                        if min2 > max2 {
                            swap_ref::<f64>(&raw mut min2, &raw mut max2);
                        }
                        let type1 = Types::range(&raw mut (*this).t, min1, max1);
                        let type2 = Types::range(&raw mut (*this).t, min2, max2);
                        check!(
                            Type::is(&raw const type1, type2) == (min1 >= min2 && max1 <= max2),
                            c"type1.Is(type2) == (min1 >= min2 && max1 <= max2)"
                        );
                        WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut j2);
                    }
                    WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut i2);
                }
                WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut j1);
            }
            WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter::inc(&raw mut i1);
        }
        // Constant(V1).Is(Constant(V2)) iff V1 = V2
        for value1 in rt::values(
            VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
            VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
        ) {
            for value2 in rt::values(
                VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
                VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
            ) {
                let const_type1 = Types::constant_object(&raw mut (*this).t, value1);
                let const_type2 = Types::constant_object(&raw mut (*this).t, value2);
                if const_type1.is_other_number_constant() && const_type2.is_other_number_constant() {
                    check!(Type::is(&raw const const_type1, const_type2) == ((*Type::as_other_number_constant(&raw const const_type1)).value() == (*Type::as_other_number_constant(&raw const const_type2)).value()), c"const_type1.Is(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.is_range() && const_type2.is_range() {
                    check!(Self::equal(this, const_type1, const_type2) == (RangeType::min(Type::as_range(&raw const const_type1)) == RangeType::min(Type::as_range(&raw const const_type2)) && RangeType::max(Type::as_range(&raw const const_type1)) == RangeType::max(Type::as_range(&raw const const_type2))), c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if Type::is_singleton(&raw const const_type1) && Type::is_singleton(&raw const const_type2) {
                    check!(
                        Type::is(&raw const const_type1, const_type2)
                            == value1.deref_object().base.eq(value2.deref_object().base),
                        c"const_type1.Is(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Range-specific subtyping

        // lub(Range(x,y)).Is(T.Union(T.integral32, T.OtherNumber))
        for mut type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if type_.is_range() {
                let lub = Type::bitset_lub_for_testing(&raw mut type_);
                check!(Type::is(&raw const lub, (*this).t.plain_number), c"lub.Is(T.PlainNumber)");
            }
        }
        // Subtyping between concrete basic types

        Self::check_unordered(this, (*this).t.boolean, (*this).t.null);
        Self::check_unordered(this, (*this).t.undefined, (*this).t.null);
        Self::check_unordered(this, (*this).t.boolean, (*this).t.undefined);
        Self::check_sub(this, (*this).t.signed_small, (*this).t.number);
        Self::check_sub(this, (*this).t.signed32, (*this).t.number);
        Self::check_sub_or_equal(this, (*this).t.signed_small, (*this).t.signed32);
        Self::check_unordered(this, (*this).t.signed_small, (*this).t.minus_zero);
        Self::check_unordered(this, (*this).t.signed32, (*this).t.unsigned32);
        Self::check_sub(this, (*this).t.unique_name, (*this).t.name);
        Self::check_sub(this, (*this).t.string, (*this).t.name);
        Self::check_sub(this, (*this).t.internalized_string, (*this).t.string);
        Self::check_sub(this, (*this).t.internalized_string, (*this).t.unique_name);
        Self::check_sub(this, (*this).t.internalized_string, (*this).t.name);
        Self::check_sub(this, (*this).t.symbol, (*this).t.unique_name);
        Self::check_sub(this, (*this).t.symbol, (*this).t.name);
        Self::check_unordered(this, (*this).t.string, (*this).t.unique_name);
        Self::check_unordered(this, (*this).t.string, (*this).t.symbol);
        Self::check_unordered(this, (*this).t.internalized_string, (*this).t.symbol);
        Self::check_sub(this, (*this).t.object, (*this).t.receiver);
        Self::check_sub(this, (*this).t.proxy, (*this).t.receiver);
        Self::check_sub(this, (*this).t.array, (*this).t.object);
        Self::check_sub(this, (*this).t.other_object, (*this).t.object);
        Self::check_sub(this, (*this).t.other_undetectable, (*this).t.object);
        Self::check_unordered(this, (*this).t.object, (*this).t.proxy);
        Self::check_unordered(this, (*this).t.array, (*this).t.undetectable);
        Self::check_unordered(this, (*this).t.other_object, (*this).t.undetectable);
        // Subtyping between concrete structural types

        Self::check_sub(this, (*this).t.smi_constant, (*this).t.signed_small);
        Self::check_sub(this, (*this).t.smi_constant, (*this).t.signed32);
        Self::check_sub(this, (*this).t.smi_constant, (*this).t.number);
        Self::check_sub(this, (*this).t.object_constant1, (*this).t.object);
        Self::check_sub(this, (*this).t.object_constant2, (*this).t.object);
        Self::check_sub(this, (*this).t.array_constant, (*this).t.object);
        Self::check_sub(this, (*this).t.array_constant, (*this).t.array);
        Self::check_sub(this, (*this).t.array_constant, (*this).t.receiver);
        Self::check_sub(this, (*this).t.uninitialized_constant, (*this).t.internal);
        Self::check_unordered(this, (*this).t.object_constant1, (*this).t.object_constant2);
        Self::check_unordered(this, (*this).t.object_constant1, (*this).t.array_constant);
        Self::check_unordered(this, (*this).t.uninitialized_constant, (*this).t.null);
        Self::check_unordered(this, (*this).t.uninitialized_constant, (*this).t.undefined);
    }

    #[inline]
    pub unsafe fn maybe(this: *mut Self) {
        // T.Maybe(Any) iff T inhabited
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(
                Type::maybe(&raw const type_, (*this).t.any) == !type_.is_none(),
                c"type.Maybe(T.Any) == !type.IsNone()"
            );
        }
        // T.Maybe(None) never
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(!Type::maybe(&raw const type_, (*this).t.none), c"!type.Maybe(T.None)");
        }
        // Reflexivity upto Inhabitation: T.Maybe(T) iff T inhabited
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            check!(Type::maybe(&raw const type_, type_) == !type_.is_none(), c"type.Maybe(type) == !type.IsNone()");
        }
        // Symmetry: T1.Maybe(T2) iff T2.Maybe(T1)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                check!(
                    Type::maybe(&raw const type1, type2) == Type::maybe(&raw const type2, type1),
                    c"type1.Maybe(type2) == type2.Maybe(type1)"
                );
            }
        }
        // T1.Maybe(T2) implies T1, T2 inhabited
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                check!(
                    !Type::maybe(&raw const type1, type2) || (!type1.is_none() && !type2.is_none()),
                    c"!type1.Maybe(type2) || (!type1.IsNone() && !type2.IsNone())"
                );
            }
        }
        // T1.Maybe(T2) implies intersect(T1, T2) inhabited
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let intersect12 = Types::intersect(&raw mut (*this).t, type1, type2);
                check!(
                    !Type::maybe(&raw const type1, type2) || !intersect12.is_none(),
                    c"!type1.Maybe(type2) || !intersect12.IsNone()"
                );
            }
        }
        // T1.Is(T2) and T1 inhabited implies T1.Maybe(T2)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                check!(
                    !(Type::is(&raw const type1, type2) && !type1.is_none()) || Type::maybe(&raw const type1, type2),
                    c"!(type1.Is(type2) && !type1.IsNone()) || type1.Maybe(type2)"
                );
            }
        }
        // Constant(V1).Maybe(Constant(V2)) iff V1 = V2
        for value1 in rt::values(
            VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
            VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
        ) {
            for value2 in rt::values(
                VectorObjectHandleAllocator::begin(&raw mut (*this).t.values).__i,
                VectorObjectHandleAllocator::end(&raw mut (*this).t.values).__i,
            ) {
                let const_type1 = Types::constant_object(&raw mut (*this).t, value1);
                let const_type2 = Types::constant_object(&raw mut (*this).t, value2);
                if const_type1.is_other_number_constant() && const_type2.is_other_number_constant() {
                    check!(Type::maybe(&raw const const_type1, const_type2) == ((*Type::as_other_number_constant(&raw const const_type1)).value() == (*Type::as_other_number_constant(&raw const const_type2)).value()), c"const_type1.Maybe(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.is_range() && const_type2.is_range() {
                    check!(Self::equal(this, const_type1, const_type2) == (RangeType::min(Type::as_range(&raw const const_type1)) == RangeType::min(Type::as_range(&raw const const_type2)) && RangeType::max(Type::as_range(&raw const const_type1)) == RangeType::max(Type::as_range(&raw const const_type2))), c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if Type::is_singleton(&raw const const_type1) && Type::is_singleton(&raw const const_type2) {
                    check!(
                        Type::maybe(&raw const const_type1, const_type2)
                            == value1.deref_object().base.eq(value2.deref_object().base),
                        c"const_type1.Maybe(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Basic types
        Self::check_disjoint(this, (*this).t.boolean, (*this).t.null);
        Self::check_disjoint(this, (*this).t.undefined, (*this).t.null);
        Self::check_disjoint(this, (*this).t.boolean, (*this).t.undefined);
        Self::check_overlap(this, (*this).t.signed_small, (*this).t.number);
        Self::check_overlap(this, (*this).t.nan, (*this).t.number);
        Self::check_disjoint(this, (*this).t.signed32, (*this).t.nan);
        Self::check_overlap(this, (*this).t.unique_name, (*this).t.name);
        Self::check_overlap(this, (*this).t.string, (*this).t.name);
        Self::check_overlap(this, (*this).t.internalized_string, (*this).t.string);
        Self::check_overlap(this, (*this).t.internalized_string, (*this).t.unique_name);
        Self::check_overlap(this, (*this).t.internalized_string, (*this).t.name);
        Self::check_overlap(this, (*this).t.symbol, (*this).t.unique_name);
        Self::check_overlap(this, (*this).t.symbol, (*this).t.name);
        Self::check_overlap(this, (*this).t.string, (*this).t.unique_name);
        Self::check_disjoint(this, (*this).t.string, (*this).t.symbol);
        Self::check_disjoint(this, (*this).t.internalized_string, (*this).t.symbol);
        Self::check_overlap(this, (*this).t.object, (*this).t.receiver);
        Self::check_overlap(this, (*this).t.other_object, (*this).t.object);
        Self::check_overlap(this, (*this).t.proxy, (*this).t.receiver);
        Self::check_disjoint(this, (*this).t.object, (*this).t.proxy);
        // Structural types
        Self::check_overlap(this, (*this).t.smi_constant, (*this).t.signed_small);
        Self::check_overlap(this, (*this).t.smi_constant, (*this).t.signed32);
        Self::check_overlap(this, (*this).t.smi_constant, (*this).t.number);
        Self::check_overlap(this, (*this).t.object_constant1, (*this).t.object);
        Self::check_overlap(this, (*this).t.object_constant2, (*this).t.object);
        Self::check_overlap(this, (*this).t.array_constant, (*this).t.object);
        Self::check_overlap(this, (*this).t.array_constant, (*this).t.receiver);
        Self::check_overlap(this, (*this).t.object_constant1, (*this).t.object_constant1);
        Self::check_disjoint(this, (*this).t.object_constant1, (*this).t.object_constant2);
        Self::check_disjoint(this, (*this).t.object_constant1, (*this).t.array_constant);
    }

    #[inline]
    pub unsafe fn union1(this: *mut Self) {
        // Identity: Union(T, None) = T
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let union_type = Types::union_(&raw mut (*this).t, type_, (*this).t.none);
            Self::check_equal(this, union_type, type_);
        }
        // Domination: Union(T, Any) = Any
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let union_type = Types::union_(&raw mut (*this).t, type_, (*this).t.any);
            Self::check_equal(this, union_type, (*this).t.any);
        }
        // Idempotence: Union(T, T) = T
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let union_type = Types::union_(&raw mut (*this).t, type_, type_);
            Self::check_equal(this, union_type, type_);
        }
        // Commutativity: Union(T1, T2) = Union(T2, T1)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                let union21 = Types::union_(&raw mut (*this).t, type2, type1);
                Self::check_equal(this, union12, union21);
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
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                check!(Type::is(&raw const type1, union12), c"type1.Is(union12)");
                check!(Type::is(&raw const type2, union12), c"type2.Is(union12)");
            }
        }
        // Upper Boundedness: T1.Is(T2) implies Union(T1, T2) = T2
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let union12 = Types::union_(&raw mut (*this).t, type1, type2);
                if Type::is(&raw const type1, type2) {
                    Self::check_equal(this, union12, type2);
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
    pub unsafe fn union3(this: *mut Self) {
        // Monotonicity: T1.Is(T2) or T1.Is(T3) implies T1.Is(Union(T2, T3))
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                for type3 in rt::values(
                    VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                    VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
                ) {
                    let union23 = Types::union_(&raw mut (*this).t, type2, type3);
                    check!(
                        !(Type::is(&raw const type1, type2) || Type::is(&raw const type1, type3))
                            || Type::is(&raw const type1, union23),
                        c"!(type1.Is(type2) || type1.Is(type3)) || type1.Is(union23)"
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn union4(this: *mut Self) {
        // Constant-constant
        Self::check_sub(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.object_constant2),
            (*this).t.object,
        );
        Self::check_overlap(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.array_constant),
            (*this).t.other_object,
        );
        Self::check_overlap(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.array_constant),
            (*this).t.other_object,
        );
        Self::check_disjoint(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.array_constant),
            (*this).t.number,
        );
        // Bitset-constant
        Self::check_sub(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.signed32),
            Types::union_(&raw mut (*this).t, (*this).t.object, (*this).t.number),
        );
        Self::check_sub(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.other_object),
            (*this).t.object,
        );
        Self::check_unordered(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.string),
            (*this).t.other_object,
        );
        Self::check_overlap(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.string),
            (*this).t.object,
        );
        Self::check_disjoint(
            this,
            Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.string),
            (*this).t.number,
        );
        // Constant-union
        Self::check_equal(
            this,
            Types::union_(
                &raw mut (*this).t,
                (*this).t.object_constant1,
                Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.object_constant2),
            ),
            Types::union_(&raw mut (*this).t, (*this).t.object_constant2, (*this).t.object_constant1),
        );
        Self::check_equal(
            this,
            Types::union_(
                &raw mut (*this).t,
                Types::union_(&raw mut (*this).t, (*this).t.array_constant, (*this).t.object_constant2),
                (*this).t.object_constant1,
            ),
            Types::union_(
                &raw mut (*this).t,
                (*this).t.object_constant2,
                Types::union_(&raw mut (*this).t, (*this).t.array_constant, (*this).t.object_constant1),
            ),
        );
        // Union-union
        Self::check_equal(
            this,
            Types::union_(
                &raw mut (*this).t,
                Types::union_(&raw mut (*this).t, (*this).t.object_constant2, (*this).t.object_constant1),
                Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.object_constant2),
            ),
            Types::union_(&raw mut (*this).t, (*this).t.object_constant2, (*this).t.object_constant1),
        );
    }

    #[inline]
    pub unsafe fn intersect(this: *mut Self) {
        // Identity: intersect(T, Any) = T
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let intersect_type = Types::intersect(&raw mut (*this).t, type_, (*this).t.any);
            Self::check_equal(this, intersect_type, type_);
        }
        // Domination: intersect(T, None) = None
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let intersect_type = Types::intersect(&raw mut (*this).t, type_, (*this).t.none);
            Self::check_equal(this, intersect_type, (*this).t.none);
        }
        // Idempotence: intersect(T, T) = T
        for type_ in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let intersect_type = Types::intersect(&raw mut (*this).t, type_, type_);
            Self::check_equal(this, intersect_type, type_);
        }
        // Commutativity: intersect(T1, T2) = intersect(T2, T1)
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let intersect12 = Types::intersect(&raw mut (*this).t, type1, type2);
                let intersect21 = Types::intersect(&raw mut (*this).t, type2, type1);
                Self::check_equal(this, intersect12, intersect21);
            }
        }
        // Lower Boundedness: T1.Is(T2) implies intersect(T1, T2) = T1
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                let intersect12 = Types::intersect(&raw mut (*this).t, type1, type2);
                if Type::is(&raw const type1, type2) {
                    Self::check_equal(this, intersect12, type1);
                }
            }
        }
        // Monotonicity: T1.Is(T2) and T1.Is(T3) implies T1.Is(intersect(T2, T3))
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            for type2 in rt::values(
                VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
            ) {
                for type3 in rt::values(
                    VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
                    VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
                ) {
                    let intersect23 = Types::intersect(&raw mut (*this).t, type2, type3);
                    check!(
                        !(Type::is(&raw const type1, type2) && Type::is(&raw const type1, type3))
                            || Type::is(&raw const type1, intersect23),
                        c"!(type1.Is(type2) && type1.Is(type3)) || type1.Is(intersect23)"
                    );
                }
            }
        }
        // Constant-union
        Self::check_equal(
            this,
            Types::intersect(
                &raw mut (*this).t,
                (*this).t.object_constant1,
                Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.object_constant2),
            ),
            (*this).t.object_constant1,
        );
        Self::check_equal(
            this,
            Types::intersect(
                &raw mut (*this).t,
                (*this).t.smi_constant,
                Types::union_(&raw mut (*this).t, (*this).t.number, (*this).t.object_constant2),
            ),
            (*this).t.smi_constant,
        );
        // Union-union
        Self::check_equal(
            this,
            Types::intersect(
                &raw mut (*this).t,
                Types::union_(&raw mut (*this).t, (*this).t.object_constant2, (*this).t.object_constant1),
                Types::union_(&raw mut (*this).t, (*this).t.object_constant1, (*this).t.object_constant2),
            ),
            Types::union_(&raw mut (*this).t, (*this).t.object_constant2, (*this).t.object_constant1),
        );
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self) {
        // get_range(Range(a, b)) = Range(a, b).
        for type1 in rt::values(
            VectorTypeAllocator::begin(&raw mut (*this).t.types).__i,
            VectorTypeAllocator::end(&raw mut (*this).t.types).__i,
        ) {
            if type1.is_range() {
                let range = Type::as_range(&Type::get_range(&raw const type1));
                check!(Type::min(&raw const type1) == RangeType::min(range), c"type1.Min() == range->Min()");
                check!(Type::max(&raw const type1) == RangeType::max(range), c"type1.Max() == range->Max()");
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
    type_info: std::ptr::null(),
    slots: TypesTestVtable {
        destroy: TypesTest::destroy,
        delete: |p0| unsafe {
            TypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIsSomeTypeTest {
    pub base: TypesTest,
}

impl TypesTestIsSomeTypeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::is_some_type(this as *mut TypesTest); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestIsSomeTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsSomeType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    938,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                938,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                938,
            ),
            UniquePtrTypesTestIsSomeTypeTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TypesTestIsSomeTypeTest>>(TestFactoryImplVtable::<
                        TypesTestIsSomeTypeTest,
                    >::new_types_test_is_some_type_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestIsSomeTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_IS_SOME_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestIsSomeTypeTestVtable {
            destroy: TypesTestIsSomeTypeTest::destroy,
            delete: |p0| unsafe {
                TypesTestIsSomeTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestIsSomeTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetTypeTest {
    pub base: TypesTest,
}

impl TypesTestBitsetTypeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::bitset(this as *mut TypesTest); }
}

pub static TYPES_TEST_BITSET_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_type_test_test_info() {
    *TYPES_TEST_BITSET_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestBitsetTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitsetType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    939,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                939,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                939,
            ),
            UniquePtrTypesTestBitsetTypeTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TypesTestBitsetTypeTest>>(TestFactoryImplVtable::<
                        TypesTestBitsetTypeTest,
                    >::new_types_test_bitset_type_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestBitsetTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_BITSET_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestBitsetTypeTestVtable {
            destroy: TypesTestBitsetTypeTest::destroy,
            delete: |p0| unsafe {
                TypesTestBitsetTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestBitsetTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestConstantTypeTest {
    pub base: TypesTest,
}

impl TypesTestConstantTypeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::constant(this as *mut TypesTest); }
}

pub static TYPES_TEST_CONSTANT_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_constant_type_test_test_info() {
    *TYPES_TEST_CONSTANT_TYPE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrTypesTestConstantTypeTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"ConstantType".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        940,
                    );
                    t_2.live()
                },
                get_type_id_types_test(),
                SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                    940,
                ),
                SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                    940,
                ),
                UniquePtrTypesTestConstantTypeTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestConstantTypeTest>>(
                        TestFactoryImplVtable::<TypesTestConstantTypeTest>::new_types_test_constant_type_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TypesTestConstantTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPES_TEST_CONSTANT_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestConstantTypeTestVtable {
            destroy: TypesTestConstantTypeTest::destroy,
            delete: |p0| unsafe {
                TypesTestConstantTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestConstantTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestRangeTypeTest {
    pub base: TypesTest,
}

impl TypesTestRangeTypeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::range(this as *mut TypesTest); }
}

pub static TYPES_TEST_RANGE_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_range_type_test_test_info() {
    *TYPES_TEST_RANGE_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestRangeTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RangeType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    941,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                941,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                941,
            ),
            UniquePtrTypesTestRangeTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestRangeTypeTest>>(TestFactoryImplVtable::<
                    TypesTestRangeTypeTest,
                >::new_types_test_range_type_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestRangeTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_RANGE_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestRangeTypeTestVtable {
            destroy: TypesTestRangeTypeTest::destroy,
            delete: |p0| unsafe {
                TypesTestRangeTypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestRangeTypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestMinMaxTest {
    pub base: TypesTest,
}

impl TypesTestMinMaxTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::min_max(this as *mut TypesTest); }
}

pub static TYPES_TEST_MIN_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_min_max_test_test_info() {
    *TYPES_TEST_MIN_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestMinMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MinMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    942,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                942,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                942,
            ),
            UniquePtrTypesTestMinMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestMinMaxTest>>(TestFactoryImplVtable::<
                    TypesTestMinMaxTest,
                >::new_types_test_min_max_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestMinMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_MIN_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestMinMaxTestVtable {
            destroy: TypesTestMinMaxTest::destroy,
            delete: |p0| unsafe {
                TypesTestMinMaxTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestMinMaxTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetGlbTest {
    pub base: TypesTest,
}

impl TypesTestBitsetGlbTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::bitset_glb(this as *mut TypesTest); }
}

pub static TYPES_TEST_BITSET_GLB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_glb_test_test_info() {
    *TYPES_TEST_BITSET_GLB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestBitsetGlbTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitsetGlb".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    943,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                943,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                943,
            ),
            UniquePtrTypesTestBitsetGlbTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestBitsetGlbTest>>(TestFactoryImplVtable::<
                    TypesTestBitsetGlbTest,
                >::new_types_test_bitset_glb_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestBitsetGlbTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_BITSET_GLB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestBitsetGlbTestVtable {
            destroy: TypesTestBitsetGlbTest::destroy,
            delete: |p0| unsafe {
                TypesTestBitsetGlbTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestBitsetGlbTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestBitsetLubTest {
    pub base: TypesTest,
}

impl TypesTestBitsetLubTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::bitset_lub(this as *mut TypesTest); }
}

pub static TYPES_TEST_BITSET_LUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_bitset_lub_test_test_info() {
    *TYPES_TEST_BITSET_LUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestBitsetLubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitsetLub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    944,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                944,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                944,
            ),
            UniquePtrTypesTestBitsetLubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestBitsetLubTest>>(TestFactoryImplVtable::<
                    TypesTestBitsetLubTest,
                >::new_types_test_bitset_lub_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestBitsetLubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_BITSET_LUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestBitsetLubTestVtable {
            destroy: TypesTestBitsetLubTest::destroy,
            delete: |p0| unsafe {
                TypesTestBitsetLubTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestBitsetLubTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIs1Test {
    pub base: TypesTest,
}

impl TypesTestIs1Test {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::is1(this as *mut TypesTest); }
}

pub static TYPES_TEST_IS1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_is1_test_test_info() {
    *TYPES_TEST_IS1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestIs1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Is1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    945,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                945,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                945,
            ),
            UniquePtrTypesTestIs1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestIs1Test>>(TestFactoryImplVtable::<
                    TypesTestIs1Test,
                >::new_types_test_is1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestIs1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_IS1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestIs1TestVtable {
            destroy: TypesTestIs1Test::destroy,
            delete: |p0| unsafe {
                TypesTestIs1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestIs1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIs2Test {
    pub base: TypesTest,
}

impl TypesTestIs2Test {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::is2(this as *mut TypesTest); }
}

pub static TYPES_TEST_IS2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_is2_test_test_info() {
    *TYPES_TEST_IS2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestIs2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Is2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    946,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                946,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                946,
            ),
            UniquePtrTypesTestIs2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestIs2Test>>(TestFactoryImplVtable::<
                    TypesTestIs2Test,
                >::new_types_test_is2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestIs2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_IS2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestIs2TestVtable {
            destroy: TypesTestIs2Test::destroy,
            delete: |p0| unsafe {
                TypesTestIs2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestIs2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestMaybeTest {
    pub base: TypesTest,
}

impl TypesTestMaybeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::maybe(this as *mut TypesTest); }
}

pub static TYPES_TEST_MAYBE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_maybe_test_test_info() {
    *TYPES_TEST_MAYBE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestMaybeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Maybe".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    947,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                947,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                947,
            ),
            UniquePtrTypesTestMaybeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestMaybeTest>>(TestFactoryImplVtable::<
                    TypesTestMaybeTest,
                >::new_types_test_maybe_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestMaybeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_MAYBE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestMaybeTestVtable {
            destroy: TypesTestMaybeTest::destroy,
            delete: |p0| unsafe {
                TypesTestMaybeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestMaybeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion1Test {
    pub base: TypesTest,
}

impl TypesTestUnion1Test {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::union1(this as *mut TypesTest); }
}

pub static TYPES_TEST_UNION1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_union1_test_test_info() {
    *TYPES_TEST_UNION1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestUnion1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    948,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                948,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                948,
            ),
            UniquePtrTypesTestUnion1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestUnion1Test>>(TestFactoryImplVtable::<
                    TypesTestUnion1Test,
                >::new_types_test_union1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestUnion1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_UNION1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestUnion1TestVtable {
            destroy: TypesTestUnion1Test::destroy,
            delete: |p0| unsafe {
                TypesTestUnion1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestUnion1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion2Test {
    pub base: TypesTest,
}

impl TypesTestUnion2Test {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static TYPES_TEST_UNION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_union2_test_test_info() {
    *TYPES_TEST_UNION2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestUnion2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    949,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                949,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                949,
            ),
            UniquePtrTypesTestUnion2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestUnion2Test>>(TestFactoryImplVtable::<
                    TypesTestUnion2Test,
                >::new_types_test_union2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestUnion2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_UNION2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestUnion2TestVtable {
            destroy: TypesTestUnion2Test::destroy,
            delete: |p0| unsafe {
                TypesTestUnion2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestUnion2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion3Test {
    pub base: TypesTest,
}

impl TypesTestUnion3Test {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::union3(this as *mut TypesTest); }
}

pub static TYPES_TEST_UNION3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_union3_test_test_info() {
    *TYPES_TEST_UNION3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestUnion3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    950,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                950,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                950,
            ),
            UniquePtrTypesTestUnion3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestUnion3Test>>(TestFactoryImplVtable::<
                    TypesTestUnion3Test,
                >::new_types_test_union3_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestUnion3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_UNION3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestUnion3TestVtable {
            destroy: TypesTestUnion3Test::destroy,
            delete: |p0| unsafe {
                TypesTestUnion3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestUnion3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestUnion4Test {
    pub base: TypesTest,
}

impl TypesTestUnion4Test {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::union4(this as *mut TypesTest); }
}

pub static TYPES_TEST_UNION4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_union4_test_test_info() {
    *TYPES_TEST_UNION4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestUnion4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    951,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                951,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                951,
            ),
            UniquePtrTypesTestUnion4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestUnion4Test>>(TestFactoryImplVtable::<
                    TypesTestUnion4Test,
                >::new_types_test_union4_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestUnion4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_UNION4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestUnion4TestVtable {
            destroy: TypesTestUnion4Test::destroy,
            delete: |p0| unsafe {
                TypesTestUnion4Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestUnion4Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestIntersectTest {
    pub base: TypesTest,
}

impl TypesTestIntersectTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::intersect(this as *mut TypesTest); }
}

pub static TYPES_TEST_INTERSECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_intersect_test_test_info() {
    *TYPES_TEST_INTERSECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestIntersectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Intersect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    952,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                952,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                952,
            ),
            UniquePtrTypesTestIntersectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestIntersectTest>>(TestFactoryImplVtable::<
                    TypesTestIntersectTest,
                >::new_types_test_intersect_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestIntersectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_INTERSECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestIntersectTestVtable {
            destroy: TypesTestIntersectTest::destroy,
            delete: |p0| unsafe {
                TypesTestIntersectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestIntersectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestDistributivityTest {
    pub base: TypesTest,
}

impl TypesTestDistributivityTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static TYPES_TEST_DISTRIBUTIVITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_distributivity_test_test_info() {
    *TYPES_TEST_DISTRIBUTIVITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestDistributivityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Distributivity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    953,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                953,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                953,
            ),
            UniquePtrTypesTestDistributivityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestDistributivityTest>>(
                    TestFactoryImplVtable::<TypesTestDistributivityTest>::new_types_test_distributivity_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestDistributivityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TYPES_TEST_DISTRIBUTIVITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestDistributivityTestVtable {
            destroy: TypesTestDistributivityTest::destroy,
            delete: |p0| unsafe {
                TypesTestDistributivityTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestDistributivityTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTestGetRangeTest {
    pub base: TypesTest,
}

impl TypesTestGetRangeTest {
    pub unsafe fn test_body(this: *mut Self) { TypesTest::get_range(this as *mut TypesTest); }
}

pub static TYPES_TEST_GET_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_types_test_get_range_test_test_info() {
    *TYPES_TEST_GET_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTypesTestGetRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    954,
                );
                t_2.live()
            },
            get_type_id_types_test(),
            SuiteApiResolver::<TypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                954,
            ),
            SuiteApiResolver::<TypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                954,
            ),
            UniquePtrTypesTestGetRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TypesTestGetRangeTest>>(TestFactoryImplVtable::<
                    TypesTestGetRangeTest,
                >::new_types_test_get_range_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTestGetRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TypesTest::construct(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TYPES_TEST_GET_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypesTest::destroy(this as *mut TypesTest); }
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
        type_info: std::ptr::null(),
        slots: TypesTestGetRangeTestVtable {
            destroy: TypesTestGetRangeTest::destroy,
            delete: |p0| unsafe {
                TypesTestGetRangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TypesTestGetRangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
