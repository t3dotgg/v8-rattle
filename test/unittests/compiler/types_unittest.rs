// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/types-unittest.cc

use crate::include::v8_internal::{SmiValuesAre31Bits, SmiValuesAre32Bits};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::Vector_const_u16;
use crate::src::common::globals::allocation_type;
use crate::src::compiler::turbofan_types::{HeapConstantType, RangeType, Type, UnionType};
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::copies::lib::__utility::swap::swap_f64;
use crate::src::copies::lib::__vector::vector::{vector_Handle_Object, vector_Type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandleVector_Object, HandleScope, Handle_Object, Handle_String_};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsHeapNumber;
use crate::src::objects::objects::Object;
use crate::src::strings::string_hasher::StringHasher;
use crate::test_::common::types_fuzz::Types;
use crate::test_::unittests::copies::include::v8_internal::WrappedIterator_f9fe;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_20b9_712_b20b9, __Cr_make_unique_5e3b_712_b5e3b, __Cr_make_unique_9321_712_59321,
    __Cr_make_unique_e7bb_712_fe7bb, __Cr_unique_ptr_1698_01698, __Cr_unique_ptr_605e_d605e,
    __Cr_unique_ptr_86ae_e86ae, make_unique_1055, make_unique_1777, make_unique_1f9c, make_unique_408d,
    make_unique_62dd, make_unique_6aa1, make_unique_7115, make_unique_7960, make_unique_899f, make_unique_b843,
    make_unique_bf85, make_unique_c7f1, make_unique_c7f9, unique_ptr_0330, unique_ptr_2e70, unique_ptr_3799,
    unique_ptr_3e1a, unique_ptr_4e0d, unique_ptr_737f, unique_ptr_8aa8, unique_ptr_8e27, unique_ptr_9dfa,
    unique_ptr_a46d, unique_ptr_ccdf, unique_ptr_e065, unique_ptr_ed2f, unique_ptr_f157,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TypesTest, SuiteApiResolver_TypesTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn IsInteger(x: f64) -> bool { rt::math::nearbyint(x) == x && !IsMinusZero(x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest {
    pub base: TestWithNativeContextAndZone,
    pub T: Types,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_vtable {
    pub destroy: unsafe fn(*mut TypesTest),
    pub delete: unsafe fn(*mut TypesTest),
    pub SetUp: unsafe fn(*mut TypesTest),
    pub TearDown: unsafe fn(*mut TypesTest),
    pub TestBody: unsafe fn(*mut TypesTest),
    pub Setup: unsafe fn(*mut TypesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_VTABLE: rt::Const<(rt::VTable<TypesTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TypesTest_vtable {
        destroy: TypesTest::dtor,
        delete: |p0| unsafe {
            TypesTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TypesTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TypesTest_VTABLE.0.0.slots as *const rt::Table;
        Types::dtor(&raw mut (*this).T);
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const TypesTest_VTABLE.0.0.slots as *const rt::Table;
        Types::ctor(
            &raw mut (*this).T,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            Isolate::random_number_generator(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
        );
    }

    #[inline]
    pub unsafe fn IsBitset(this: *mut Self, type_: Type) -> bool { type_.IsBitset() }

    #[inline]
    pub unsafe fn IsUnion(this: *mut Self, mut type_: Type) -> bool { Type::IsUnionForTesting(&raw mut type_) }

    #[inline]
    pub unsafe fn AsBitset(this: *mut Self, mut type_: Type) -> usize { Type::AsBitsetForTesting(&raw mut type_) }

    #[inline]
    pub unsafe fn AsUnion(this: *mut Self, mut type_: Type) -> *const UnionType {
        Type::AsUnionForTesting(&raw mut type_)
    }

    #[inline]
    pub unsafe fn Equal(this: *mut Self, type1: Type, type2: Type) -> bool {
        Type::Equals(&raw const type1, type2)
            && Self::IsBitset(this, type1) == Self::IsBitset(this, type2)
            && Self::IsUnion(this, type1) == Self::IsUnion(this, type2)
            && Type::NumConstants(&raw const type1) == Type::NumConstants(&raw const type2)
            && (!Self::IsBitset(this, type1) || Self::AsBitset(this, type1) == Self::AsBitset(this, type2))
            && (!Self::IsUnion(this, type1)
                || (*Self::AsUnion(this, type1)).base.LengthForTesting()
                    == (*Self::AsUnion(this, type2)).base.LengthForTesting())
    }

    #[inline]
    pub unsafe fn CheckEqual(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(Self::Equal(this, type1, type2), V8_Fatal, c"Equal(type1, type2)");
    }

    #[inline]
    pub unsafe fn CheckSub(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(Type::Is(&raw const type1, type2), V8_Fatal, c"type1.Is(type2)");
        rt::check!(!Type::Is(&raw const type2, type1), V8_Fatal, c"!type2.Is(type1)");
        if Self::IsBitset(this, type1) && Self::IsBitset(this, type2) {
            rt::check!(
                Self::AsBitset(this, type1) != Self::AsBitset(this, type2),
                V8_Fatal,
                c"this->AsBitset(type1) != this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn CheckSubOrEqual(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(Type::Is(&raw const type1, type2), V8_Fatal, c"type1.Is(type2)");
        if Self::IsBitset(this, type1) && Self::IsBitset(this, type2) {
            rt::check!(
                (Self::AsBitset(this, type1) | Self::AsBitset(this, type2)) == Self::AsBitset(this, type2),
                V8_Fatal,
                c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn CheckUnordered(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(!Type::Is(&raw const type1, type2), V8_Fatal, c"!type1.Is(type2)");
        rt::check!(!Type::Is(&raw const type2, type1), V8_Fatal, c"!type2.Is(type1)");
        if Self::IsBitset(this, type1) && Self::IsBitset(this, type2) {
            rt::check!(
                Self::AsBitset(this, type1) != Self::AsBitset(this, type2),
                V8_Fatal,
                c"this->AsBitset(type1) != this->AsBitset(type2)"
            );
        }
    }

    #[inline]
    pub unsafe fn CheckOverlap(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(Type::Maybe(&raw const type1, type2), V8_Fatal, c"type1.Maybe(type2)");
        rt::check!(Type::Maybe(&raw const type2, type1), V8_Fatal, c"type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn CheckDisjoint(this: *mut Self, type1: Type, type2: Type) {
        rt::check!(!Type::Is(&raw const type1, type2), V8_Fatal, c"!type1.Is(type2)");
        rt::check!(!Type::Is(&raw const type2, type1), V8_Fatal, c"!type2.Is(type1)");
        rt::check!(!Type::Maybe(&raw const type1, type2), V8_Fatal, c"!type1.Maybe(type2)");
        rt::check!(!Type::Maybe(&raw const type2, type1), V8_Fatal, c"!type2.Maybe(type1)");
    }

    #[inline]
    pub unsafe fn IsSomeType(this: *mut Self) {
        for t in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let _cmp = CmpEQImpl_i32_i32(
                1,
                (Self::IsBitset(this, t) as i32)
                    .wrapping_add(t.IsHeapConstant() as i32)
                    .wrapping_add(t.IsRange() as i32)
                    .wrapping_add(t.IsOtherNumberConstant() as i32)
                    .wrapping_add(Self::IsUnion(this, t) as i32),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == this->IsBitset(t) + t.IsHeapConstant() + t.IsRange() + t.IsOtherNumberConstant() + this->IsUnion(t)");
        }
    }

    #[inline]
    pub unsafe fn Bitset(this: *mut Self) {
        rt::check!(Self::IsBitset(this, (*this).T.None_), V8_Fatal, c"this->IsBitset(T.None)");
        rt::check!(Self::IsBitset(this, (*this).T.Any), V8_Fatal, c"this->IsBitset(T.Any)");
        rt::check!(0 == Self::AsBitset(this, (*this).T.None_), V8_Fatal, c"bitset(0) == this->AsBitset(T.None)");
        rt::check!(
            0xFFFFFFFFFFFFFFFE == Self::AsBitset(this, (*this).T.Any),
            V8_Fatal,
            c"bitset(0xFFFFFFFFFFFFFFFEu) == this->AsBitset(T.Any)"
        );
        // Union(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                rt::check!(
                    !(Self::IsBitset(this, type1) && Self::IsBitset(this, type2)) || Self::IsBitset(this, union12),
                    V8_Fatal,
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // Intersect(T1, T2) is bitset for bitsets T1,T2
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let intersect12 = Types::Intersect(&raw mut (*this).T, type1, type2);
                rt::check!(
                    !(Self::IsBitset(this, type1) && Self::IsBitset(this, type2)) || Self::IsBitset(this, intersect12),
                    V8_Fatal,
                    c"!(this->IsBitset(type1) && this->IsBitset(type2)) || this->IsBitset(intersect12)"
                );
            }
        }
        // Union(T1, T2) is bitset if T2 is bitset and T1.Is(T2)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                rt::check!(
                    !(Self::IsBitset(this, type2) && Type::Is(&raw const type1, type2))
                        || Self::IsBitset(this, union12),
                    V8_Fatal,
                    c"!(this->IsBitset(type2) && type1.Is(type2)) || this->IsBitset(union12)"
                );
            }
        }
        // Union(T1, T2) is bitwise disjunction for bitsets T1,T2
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                if Self::IsBitset(this, type1) && Self::IsBitset(this, type2) {
                    rt::check!(
                        (Self::AsBitset(this, type1) | Self::AsBitset(this, type2)) == Self::AsBitset(this, union12),
                        V8_Fatal,
                        c"(this->AsBitset(type1) | this->AsBitset(type2)) == this->AsBitset(union12)"
                    );
                }
            }
        }
        // Intersect(T1, T2) is bitwise conjunction for bitsets T1,T2 (modulo None)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                if Self::IsBitset(this, type1) && Self::IsBitset(this, type2) {
                    let intersect12 = Types::Intersect(&raw mut (*this).T, type1, type2);
                    let bits: usize = Self::AsBitset(this, type1) & Self::AsBitset(this, type2);
                    rt::check!(
                        bits == Self::AsBitset(this, intersect12),
                        V8_Fatal,
                        c"bits == this->AsBitset(intersect12)"
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Constant(this: *mut Self) {
        // Constructor
        for value in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
            vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
        ) {
            let type_ = Types::Constant_Handle_Object(&raw mut (*this).T, value);
            rt::check!(
                type_.IsBitset() || type_.IsHeapConstant() || type_.IsOtherNumberConstant() || type_.IsRange(),
                V8_Fatal,
                c"type.IsBitset() || type.IsHeapConstant() || type.IsOtherNumberConstant() || type.IsRange()"
            );
        }
        // Value attribute
        for value in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
            vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
        ) {
            let type_ = Types::Constant_Handle_Object(&raw mut (*this).T, value);
            if type_.IsHeapConstant() {
                rt::check!(
                    value.base.address()
                        == HeapConstantType::Value(Type::AsHeapConstant(&raw const type_)).base.address(),
                    V8_Fatal,
                    c"value.address() == type.AsHeapConstant()->Value().address()"
                );
            } else if type_.IsOtherNumberConstant() {
                rt::check!(IsHeapNumber(value.op_deref()), V8_Fatal, c"IsHeapNumber(*value)");
                rt::check!(
                    Object::NumberValue_Tagged_Object(value.op_deref())
                        == (*Type::AsOtherNumberConstant(&raw const type_)).Value(),
                    V8_Fatal,
                    c"Object::NumberValue(*value) == type.AsOtherNumberConstant()->Value()"
                );
            } else if type_.IsRange() {
                rt::check!(type_.IsRange(), V8_Fatal, c"type.IsRange()");
                let v = Object::NumberValue_Tagged_Object(value.op_deref());
                rt::check!(
                    v == RangeType::Min(Type::AsRange(&raw const type_))
                        && v == RangeType::Max(Type::AsRange(&raw const type_)),
                    V8_Fatal,
                    c"v == type.AsRange()->Min() && v == type.AsRange()->Max()"
                );
            } else {
                rt::check!(
                    Type::IsSingleton(&raw const type_)
                        || Type::Is(&raw const type_, Type::Hole())
                        || Type::Is(&raw const type_, Type::String_()),
                    V8_Fatal,
                    c"type.IsSingleton() || type.Is(Type::Hole()) || type.Is(Type::String())"
                );
            }
        }
        // Functionality & Injectivity: Constant(V1) = Constant(V2) iff V1 = V2
        for value1 in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
            vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
        ) {
            for value2 in rt::values(
                vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
                vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
            ) {
                let type1 = Types::Constant_Handle_Object(&raw mut (*this).T, value1);
                let type2 = Types::Constant_Handle_Object(&raw mut (*this).T, value2);
                if type1.IsOtherNumberConstant() && type2.IsOtherNumberConstant() {
                    rt::check!(Self::Equal(this, type1, type2) == ((*Type::AsOtherNumberConstant(&raw const type1)).Value() == (*Type::AsOtherNumberConstant(&raw const type2)).Value()), V8_Fatal, c"Equal(type1, type2) == (type1.AsOtherNumberConstant()->Value() == type2.AsOtherNumberConstant()->Value())");
                } else if type1.IsRange() && type2.IsRange() {
                    rt::check!(Self::Equal(this, type1, type2) == (RangeType::Min(Type::AsRange(&raw const type1)) == RangeType::Min(Type::AsRange(&raw const type2)) && RangeType::Max(Type::AsRange(&raw const type1)) == RangeType::Max(Type::AsRange(&raw const type2))), V8_Fatal, c"Equal(type1, type2) == ((type1.AsRange()->Min() == type2.AsRange()->Min()) && (type1.AsRange()->Max() == type2.AsRange()->Max()))");
                } else if Type::IsSingleton(&raw const type1) || Type::IsSingleton(&raw const type2) {
                    rt::check!(
                        Self::Equal(this, type1, type2) == value1.op_deref().base.op_eq_1_usize(value2.op_deref().base),
                        V8_Fatal,
                        c"Equal(type1, type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Typing of numbers
        let fac = Isolate::factory(TestWithNativeContext::isolate(this as *const TestWithNativeContext));
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0.0), (*this).T.UnsignedSmall),
            V8_Fatal,
            c"T.Constant(0).Is(T.UnsignedSmall)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 1.0), (*this).T.UnsignedSmall),
            V8_Fatal,
            c"T.Constant(1).Is(T.UnsignedSmall)"
        );
        rt::check!(
            Type::Equals(&Types::Constant(&raw mut (*this).T, 42.0), Types::Range(&raw mut (*this).T, 42.0, 42.0)),
            V8_Fatal,
            c"T.Constant(42).Equals(T.Range(42, 42))"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 1073741823.0), (*this).T.UnsignedSmall),
            V8_Fatal,
            c"T.Constant(0x3FFFFFFF).Is(T.UnsignedSmall)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, -1.0), (*this).T.Negative31),
            V8_Fatal,
            c"T.Constant(-1).Is(T.Negative31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0x3FFFFFFFi32.wrapping_neg() as f64), (*this).T.Negative31),
            V8_Fatal,
            c"T.Constant(-0x3FFFFFFF).Is(T.Negative31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0x40000000i32.wrapping_neg() as f64), (*this).T.Negative31),
            V8_Fatal,
            c"T.Constant(-0x40000000).Is(T.Negative31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 1073741824.0), (*this).T.Unsigned31),
            V8_Fatal,
            c"T.Constant(0x40000000).Is(T.Unsigned31)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 1073741824.0), (*this).T.Unsigned30),
            V8_Fatal,
            c"!T.Constant(0x40000000).Is(T.Unsigned30)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 2147483647.0), (*this).T.Unsigned31),
            V8_Fatal,
            c"T.Constant(0x7FFFFFFF).Is(T.Unsigned31)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 2147483647.0), (*this).T.Unsigned30),
            V8_Fatal,
            c"!T.Constant(0x7FFFFFFF).Is(T.Unsigned30)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0x40000001i32.wrapping_neg() as f64), (*this).T.Negative32),
            V8_Fatal,
            c"T.Constant(-0x40000001).Is(T.Negative32)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 0x40000001i32.wrapping_neg() as f64), (*this).T.Negative31),
            V8_Fatal,
            c"!T.Constant(-0x40000001).Is(T.Negative31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg() as f64), (*this).T.Negative32),
            V8_Fatal,
            c"T.Constant(-0x7FFFFFFF).Is(T.Negative32)"
        );
        rt::check!(
            !Type::Is(
                &Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg().wrapping_sub(1) as f64),
                (*this).T.Negative31
            ),
            V8_Fatal,
            c"!T.Constant(-0x7FFFFFFF - 1).Is(T.Negative31)"
        );
        if SmiValuesAre31Bits() {
            rt::check!(
                !Type::Is(&Types::Constant(&raw mut (*this).T, 1073741824.0), (*this).T.UnsignedSmall),
                V8_Fatal,
                c"!T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            rt::check!(
                !Type::Is(&Types::Constant(&raw mut (*this).T, 2147483647.0), (*this).T.UnsignedSmall),
                V8_Fatal,
                c"!T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            rt::check!(
                !Type::Is(
                    &Types::Constant(&raw mut (*this).T, 0x40000001i32.wrapping_neg() as f64),
                    (*this).T.SignedSmall
                ),
                V8_Fatal,
                c"!T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            rt::check!(
                !Type::Is(
                    &Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg().wrapping_sub(1) as f64),
                    (*this).T.SignedSmall
                ),
                V8_Fatal,
                c"!T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        } else {
            rt::check!(SmiValuesAre32Bits(), V8_Fatal, c"SmiValuesAre32Bits()");
            rt::check!(
                Type::Is(&Types::Constant(&raw mut (*this).T, 1073741824.0), (*this).T.UnsignedSmall),
                V8_Fatal,
                c"T.Constant(0x40000000).Is(T.UnsignedSmall)"
            );
            rt::check!(
                Type::Is(&Types::Constant(&raw mut (*this).T, 2147483647.0), (*this).T.UnsignedSmall),
                V8_Fatal,
                c"T.Constant(0x7FFFFFFF).Is(T.UnsignedSmall)"
            );
            rt::check!(
                Type::Is(
                    &Types::Constant(&raw mut (*this).T, 0x40000001i32.wrapping_neg() as f64),
                    (*this).T.SignedSmall
                ),
                V8_Fatal,
                c"T.Constant(-0x40000001).Is(T.SignedSmall)"
            );
            rt::check!(
                Type::Is(
                    &Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg().wrapping_sub(1) as f64),
                    (*this).T.SignedSmall
                ),
                V8_Fatal,
                c"T.Constant(-0x7FFFFFFF - 1).Is(T.SignedSmall)"
            );
        }
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 2147483648.0), (*this).T.Unsigned32),
            V8_Fatal,
            c"T.Constant(0x80000000u).Is(T.Unsigned32)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 2147483648.0), (*this).T.Unsigned31),
            V8_Fatal,
            c"!T.Constant(0x80000000u).Is(T.Unsigned31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 4294967295.0), (*this).T.Unsigned32),
            V8_Fatal,
            c"T.Constant(0xFFFFFFFFu).Is(T.Unsigned32)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 4294967295.0), (*this).T.Unsigned31),
            V8_Fatal,
            c"!T.Constant(0xFFFFFFFFu).Is(T.Unsigned31)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 4294967295.0 + 1.0), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(0xFFFFFFFFu + 1.0).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 4294967295.0 + 1.0), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(0xFFFFFFFFu + 1.0).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(
                &Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg() as f64 - 2.0),
                (*this).T.PlainNumber
            ),
            V8_Fatal,
            c"T.Constant(-0x7FFFFFFF - 2.0).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(
                &Types::Constant(&raw mut (*this).T, 0x7FFFFFFFi32.wrapping_neg() as f64 - 2.0),
                (*this).T.Integral32
            ),
            V8_Fatal,
            c"!T.Constant(-0x7FFFFFFF - 2.0).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 0.1), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(0.1).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 0.1), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(0.1).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, -10.1), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(-10.1).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, -10.1), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(-10.1).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, 10e60), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(10e60).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, 10e60), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(10e60).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, -1.0 * 0.0), (*this).T.MinusZero),
            V8_Fatal,
            c"T.Constant(-1.0 * 0.0).Is(T.MinusZero)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, f64::INFINITY), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(V8_INFINITY).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, f64::INFINITY), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(V8_INFINITY).Is(T.Integral32)"
        );
        rt::check!(
            Type::Is(&Types::Constant(&raw mut (*this).T, -f64::INFINITY), (*this).T.PlainNumber),
            V8_Fatal,
            c"T.Constant(-V8_INFINITY).Is(T.PlainNumber)"
        );
        rt::check!(
            !Type::Is(&Types::Constant(&raw mut (*this).T, -f64::INFINITY), (*this).T.Integral32),
            V8_Fatal,
            c"!T.Constant(-V8_INFINITY).Is(T.Integral32)"
        );
        // Typing of Strings
        let s1 = Types::CanonicalHandle_String_(
            &raw mut (*this).T,
            FactoryBase_Factory::NewStringFromAsciiChecked(
                fac as *mut FactoryBase_Factory,
                c"a".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            Type::Is(
                &Types::Constant_Handle_Object(&raw mut (*this).T, Handle_Object::new_String_(s1)),
                (*this).T.InternalizedString
            ),
            V8_Fatal,
            c"T.Constant(s1).Is(T.InternalizedString)"
        );
        let s2 = Handle_String_::new_InternalizedString(Types::CanonicalHandle_InternalizedString(
            &raw mut (*this).T,
            FactoryBase_Factory::NewTwoByteInternalizedString(
                fac as *mut FactoryBase_Factory,
                Vector_const_u16::new_u16_ptr(TypesTest_Constant_two_byte.p() as *const u16, 1),
                StringHasher::HashSequentialString_u16(
                    TypesTest_Constant_two_byte.p() as *const u16,
                    1,
                    HashSeed::new_Isolate_ptr(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
                    std::ptr::null_mut::<optional_bool>(),
                ),
            ),
        ));
        rt::check!(
            Type::Is(
                &Types::Constant_Handle_Object(&raw mut (*this).T, Handle_Object::new_String_(s2)),
                (*this).T.InternalizedString
            ),
            V8_Fatal,
            c"T.Constant(s2).Is(T.InternalizedString)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant_Handle_Object(
                    &raw mut (*this).T,
                    Handle_Object::new_TheHole(FactoryBase_Factory::the_hole_value(fac as *mut FactoryBase_Factory))
                ),
                (*this).T.Hole
            ),
            V8_Fatal,
            c"T.Constant(fac->the_hole_value()).Equals(T.Hole)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant_Handle_Object(
                    &raw mut (*this).T,
                    Handle_Object::new_PropertyCellHole(FactoryBase_Factory::property_cell_hole_value(
                        fac as *mut FactoryBase_Factory
                    ))
                ),
                (*this).T.Hole
            ),
            V8_Fatal,
            c"T.Constant(fac->property_cell_hole_value()).Equals(T.Hole)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant_Handle_Object(
                    &raw mut (*this).T,
                    Handle_Object::new_HashTableHole(FactoryBase_Factory::hash_table_hole_value(
                        fac as *mut FactoryBase_Factory
                    ))
                ),
                (*this).T.Hole
            ),
            V8_Fatal,
            c"T.Constant(fac->hash_table_hole_value()).Equals(T.Hole)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant_Handle_Object(
                    &raw mut (*this).T,
                    Handle_Object::new_Null(FactoryBase_Factory::null_value(fac as *mut FactoryBase_Factory))
                ),
                (*this).T.Null
            ),
            V8_Fatal,
            c"T.Constant(fac->null_value()).Equals(T.Null)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant_Handle_Object(
                    &raw mut (*this).T,
                    Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(fac as *mut FactoryBase_Factory))
                ),
                (*this).T.Undefined
            ),
            V8_Fatal,
            c"T.Constant(fac->undefined_value()).Equals(T.Undefined)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant(
                    &raw mut (*this).T,
                    HeapNumber::value(
                        FactoryBase_Factory::minus_zero_value(fac as *mut FactoryBase_Factory).op_arrow().op_arrow()
                    )
                ),
                (*this).T.MinusZero
            ),
            V8_Fatal,
            c"T.Constant(fac->minus_zero_value()->value()).Equals(T.MinusZero)"
        );
        rt::check!(
            Type::Equals(&Types::Constant(&raw mut (*this).T, -0.0), (*this).T.MinusZero),
            V8_Fatal,
            c"T.Constant(-0.0).Equals(T.MinusZero)"
        );
        rt::check!(
            Type::Equals(
                &Types::Constant(
                    &raw mut (*this).T,
                    HeapNumber::value(
                        FactoryBase_Factory::nan_value(fac as *mut FactoryBase_Factory).op_arrow().op_arrow()
                    )
                ),
                (*this).T.NaN
            ),
            V8_Fatal,
            c"T.Constant(fac->nan_value()->value()).Equals(T.NaN)"
        );
        rt::check!(
            Type::Equals(&Types::Constant(&raw mut (*this).T, f64::NAN), (*this).T.NaN),
            V8_Fatal,
            c"T.Constant(std::numeric_limits<double>::quiet_NaN()).Equals(T.NaN)"
        );
    }
}

pub static TypesTest_Constant_two_byte: rt::Const<[u16; 1]> = rt::Const::new([0x2603]);

impl TypesTest {
    #[inline]
    pub unsafe fn Range(this: *mut Self) {
        // Constructor
        let mut begin_1 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
        let end_1 = DirectHandleVector_Object::end(&raw mut (*this).T.integers);
        while !WrappedIterator_f9fe::op_eq_1684(&raw const begin_1, &raw const end_1) {
            let value1 = *begin_1.op_deref();
            let mut begin_2 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
            let end_2 = DirectHandleVector_Object::end(&raw mut (*this).T.integers);
            while !WrappedIterator_f9fe::op_eq_1684(&raw const begin_2, &raw const end_2) {
                let value2 = *begin_2.op_deref();
                let mut min = Object::NumberValue_Tagged_Object(value1.op_deref());
                let mut max = Object::NumberValue_Tagged_Object(value2.op_deref());
                if min > max {
                    swap_f64(&raw mut min, &raw mut max);
                }
                let type_ = Types::Range(&raw mut (*this).T, min, max);
                rt::check!(type_.IsRange(), V8_Fatal, c"type.IsRange()");
                WrappedIterator_f9fe::op_inc(&raw mut begin_2);
            }
            WrappedIterator_f9fe::op_inc(&raw mut begin_1);
        }
        // Range attributes
        let mut begin_3 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
        let end_3 = DirectHandleVector_Object::end(&raw mut (*this).T.integers);
        while !WrappedIterator_f9fe::op_eq_1684(&raw const begin_3, &raw const end_3) {
            let value1 = *begin_3.op_deref();
            let mut begin_4 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
            let end_4 = DirectHandleVector_Object::end(&raw mut (*this).T.integers);
            while !WrappedIterator_f9fe::op_eq_1684(&raw const begin_4, &raw const end_4) {
                let value2 = *begin_4.op_deref();
                let mut min = Object::NumberValue_Tagged_Object(value1.op_deref());
                let mut max = Object::NumberValue_Tagged_Object(value2.op_deref());
                if min > max {
                    swap_f64(&raw mut min, &raw mut max);
                }
                let type_ = Types::Range(&raw mut (*this).T, min, max);
                rt::check!(
                    min == RangeType::Min(Type::AsRange(&raw const type_)),
                    V8_Fatal,
                    c"min == type.AsRange()->Min()"
                );
                rt::check!(
                    max == RangeType::Max(Type::AsRange(&raw const type_)),
                    V8_Fatal,
                    c"max == type.AsRange()->Max()"
                );
                WrappedIterator_f9fe::op_inc(&raw mut begin_4);
            }
            WrappedIterator_f9fe::op_inc(&raw mut begin_3);
        }
        // Functionality & Injectivity:
        // Range(min1, max1) = Range(min2, max2) <=> min1 = min2 /\ max1 = max2
        let mut i1 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
        while !WrappedIterator_f9fe::op_eq_1684(
            &raw const i1,
            &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
        ) {
            let mut j1 = i1;
            while !WrappedIterator_f9fe::op_eq_1684(
                &raw const j1,
                &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
            ) {
                let mut i2 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
                while !WrappedIterator_f9fe::op_eq_1684(
                    &raw const i2,
                    &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
                ) {
                    let mut j2 = i2;
                    while !WrappedIterator_f9fe::op_eq_1684(
                        &raw const j2,
                        &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
                    ) {
                        let mut min1 = Object::NumberValue_Tagged_Object((*i1.op_deref()).op_deref());
                        let mut max1 = Object::NumberValue_Tagged_Object((*j1.op_deref()).op_deref());
                        let mut min2 = Object::NumberValue_Tagged_Object((*i2.op_deref()).op_deref());
                        let mut max2 = Object::NumberValue_Tagged_Object((*j2.op_deref()).op_deref());
                        if min1 > max1 {
                            swap_f64(&raw mut min1, &raw mut max1);
                        }
                        if min2 > max2 {
                            swap_f64(&raw mut min2, &raw mut max2);
                        }
                        let type1 = Types::Range(&raw mut (*this).T, min1, max1);
                        let type2 = Types::Range(&raw mut (*this).T, min2, max2);
                        rt::check!(
                            Self::Equal(this, type1, type2) == (min1 == min2 && max1 == max2),
                            V8_Fatal,
                            c"Equal(type1, type2) == (min1 == min2 && max1 == max2)"
                        );
                        WrappedIterator_f9fe::op_inc(&raw mut j2);
                    }
                    WrappedIterator_f9fe::op_inc(&raw mut i2);
                }
                WrappedIterator_f9fe::op_inc(&raw mut j1);
            }
            WrappedIterator_f9fe::op_inc(&raw mut i1);
        }
    }

    #[inline]
    pub unsafe fn MinMax(this: *mut Self) {
        // If b is regular numeric bitset, then b.Min() and b.Max() are integers.
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if Self::IsBitset(this, type_)
                && Type::Is(&raw const type_, (*this).T.Number)
                && !Type::Is(&raw const type_, (*this).T.NaN)
            {
                rt::check!(
                    IsInteger(Type::Min(&raw const type_)) && IsInteger(Type::Max(&raw const type_)),
                    V8_Fatal,
                    c"IsInteger(type.Min()) && IsInteger(type.Max())"
                );
            }
        }
        // If b1 and b2 are regular numeric bitsets with b1.Is(b2), then
        // b1.Min() >= b2.Min() and b1.Max() <= b2.Max().
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                if Self::IsBitset(this, type1)
                    && Type::Is(&raw const type1, type2)
                    && Type::Is(&raw const type2, (*this).T.Number)
                    && !Type::Is(&raw const type1, (*this).T.NaN)
                    && !Type::Is(&raw const type2, (*this).T.NaN)
                {
                    rt::check!(
                        Type::Min(&raw const type1) >= Type::Min(&raw const type2),
                        V8_Fatal,
                        c"type1.Min() >= type2.Min()"
                    );
                    rt::check!(
                        Type::Max(&raw const type1) <= Type::Max(&raw const type2),
                        V8_Fatal,
                        c"type1.Max() <= type2.Max()"
                    );
                }
            }
        }
        // Lub(Range(x,y)).Min() <= x and y <= Lub(Range(x,y)).Max()
        for mut type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if type_.IsRange() {
                let lub = Type::BitsetLubForTesting(&raw mut type_);
                rt::check!(
                    Type::Min(&raw const lub) <= Type::Min(&raw const type_)
                        && Type::Max(&raw const type_) <= Type::Max(&raw const lub),
                    V8_Fatal,
                    c"lub.Min() <= type.Min() && type.Max() <= lub.Max()"
                );
            }
        }
        // Rangification: If T.Is(Range(-inf,+inf)) and T is inhabited, then
        // T.Is(Range(T.Min(), T.Max())).
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(
                !Type::Is(&raw const type_, (*this).T.Integer)
                    || type_.IsNone()
                    || Type::Is(
                        &raw const type_,
                        Types::Range(&raw mut (*this).T, Type::Min(&raw const type_), Type::Max(&raw const type_))
                    ),
                V8_Fatal,
                c"!type.Is(T.Integer) || type.IsNone() || type.Is(T.Range(type.Min(), type.Max()))"
            );
        }
    }

    #[inline]
    pub unsafe fn BitsetGlb(this: *mut Self) {
        // Lower: (T->BitsetGlb()).Is(T)
        for mut type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let glb = Type::BitsetGlbForTesting(&raw mut type_);
            rt::check!(Type::Is(&raw const glb, type_), V8_Fatal, c"glb.Is(type)");
        }
        // Greatest: If T1.IsBitset() and T1.Is(T2), then T1.Is(T2->BitsetGlb())
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for mut type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let glb2 = Type::BitsetGlbForTesting(&raw mut type2);
                rt::check!(
                    !Self::IsBitset(this, type1)
                        || !Type::Is(&raw const type1, type2)
                        || Type::Is(&raw const type1, glb2),
                    V8_Fatal,
                    c"!this->IsBitset(type1) || !type1.Is(type2) || type1.Is(glb2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->BitsetGlb()).Is(T2->BitsetGlb())
        for mut type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for mut type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let glb1 = Type::BitsetGlbForTesting(&raw mut type1);
                let glb2 = Type::BitsetGlbForTesting(&raw mut type2);
                rt::check!(
                    !Type::Is(&raw const type1, type2) || Type::Is(&raw const glb1, glb2),
                    V8_Fatal,
                    c"!type1.Is(type2) || glb1.Is(glb2)"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn BitsetLub(this: *mut Self) {
        // Upper: T.Is(T->BitsetLub())
        for mut type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let lub = Type::BitsetLubForTesting(&raw mut type_);
            rt::check!(Type::Is(&raw const type_, lub), V8_Fatal, c"type.Is(lub)");
        }
        // Least: If T2.IsBitset() and T1.Is(T2), then (T1->BitsetLub()).Is(T2)
        for mut type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let lub1 = Type::BitsetLubForTesting(&raw mut type1);
                rt::check!(
                    !Self::IsBitset(this, type2)
                        || !Type::Is(&raw const type1, type2)
                        || Type::Is(&raw const lub1, type2),
                    V8_Fatal,
                    c"!this->IsBitset(type2) || !type1.Is(type2) || lub1.Is(type2)"
                );
            }
        }
        // Monotonicity: T1.Is(T2) implies (T1->BitsetLub()).Is(T2->BitsetLub())
        for mut type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for mut type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let lub1 = Type::BitsetLubForTesting(&raw mut type1);
                let lub2 = Type::BitsetLubForTesting(&raw mut type2);
                rt::check!(
                    !Type::Is(&raw const type1, type2) || Type::Is(&raw const lub1, lub2),
                    V8_Fatal,
                    c"!type1.Is(type2) || lub1.Is(lub2)"
                );
            }
        }
    }

    #[inline]
    pub unsafe fn Is1(this: *mut Self) {
        // Least Element (Bottom): None.Is(T)
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(Type::Is(&raw const (*this).T.None_, type_), V8_Fatal, c"T.None.Is(type)");
        }
        // Greatest Element (Top): T.Is(Any)
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(Type::Is(&raw const type_, (*this).T.Any), V8_Fatal, c"type.Is(T.Any)");
        }
        // Bottom Uniqueness: T.Is(None) implies T = None
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if Type::Is(&raw const type_, (*this).T.None_) {
                Self::CheckEqual(this, type_, (*this).T.None_);
            }
        }
        // Top Uniqueness: Any.Is(T) implies T = Any
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if Type::Is(&raw const (*this).T.Any, type_) {
                Self::CheckEqual(this, type_, (*this).T.Any);
            }
        }
        // Reflexivity: T.Is(T)
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(Type::Is(&raw const type_, type_), V8_Fatal, c"type.Is(type)");
        }
        // Transitivity: T1.Is(T2) and T2.Is(T3) implies T1.Is(T3)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                for type3 in rt::values(
                    vector_Type::begin(&raw mut (*this).T.types).__i_,
                    vector_Type::end(&raw mut (*this).T.types).__i_,
                ) {
                    rt::check!(
                        !(Type::Is(&raw const type1, type2) && Type::Is(&raw const type2, type3))
                            || Type::Is(&raw const type1, type3),
                        V8_Fatal,
                        c"!(type1.Is(type2) && type2.Is(type3)) || type1.Is(type3)"
                    );
                }
            }
        }
        // Antisymmetry: T1.Is(T2) and T2.Is(T1) iff T1 = T2
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                rt::check!(
                    (Type::Is(&raw const type1, type2) && Type::Is(&raw const type2, type1))
                        == Self::Equal(this, type1, type2),
                    V8_Fatal,
                    c"(type1.Is(type2) && type2.Is(type1)) == Equal(type1, type2)"
                );
            }
        }
        // (In-)Compatibilities.
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                rt::check!(!Type::Is(&raw const type1, type2) || Self::IsBitset(this, type2) || Self::IsUnion(this, type2) || Self::IsUnion(this, type1) || (type1.IsHeapConstant() && type2.IsHeapConstant()) || (Self::IsBitset(this, type1) && type2.IsRange()) || (type1.IsRange() && type2.IsRange()) || (type1.IsOtherNumberConstant() && type2.IsOtherNumberConstant()) || type1.IsNone(), V8_Fatal, c"!type1.Is(type2) || this->IsBitset(type2) || this->IsUnion(type2) || this->IsUnion(type1) || (type1.IsHeapConstant() && type2.IsHeapConstant()) || (this->IsBitset(type1) && type2.IsRange()) || (type1.IsRange() && type2.IsRange()) || (type1.IsOtherNumberConstant() && type2.IsOtherNumberConstant()) || type1.IsNone()");
            }
        }
    }

    #[inline]
    pub unsafe fn Is2(this: *mut Self) {
        // Range(X1, Y1).Is(Range(X2, Y2)) iff X1 >= X2 /\ Y1 <= Y2
        let mut i1 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
        while !WrappedIterator_f9fe::op_eq_1684(
            &raw const i1,
            &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
        ) {
            let mut j1 = i1;
            while !WrappedIterator_f9fe::op_eq_1684(
                &raw const j1,
                &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
            ) {
                let mut i2 = DirectHandleVector_Object::begin(&raw mut (*this).T.integers);
                while !WrappedIterator_f9fe::op_eq_1684(
                    &raw const i2,
                    &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
                ) {
                    let mut j2 = i2;
                    while !WrappedIterator_f9fe::op_eq_1684(
                        &raw const j2,
                        &DirectHandleVector_Object::end(&raw mut (*this).T.integers),
                    ) {
                        let mut min1 = Object::NumberValue_Tagged_Object((*i1.op_deref()).op_deref());
                        let mut max1 = Object::NumberValue_Tagged_Object((*j1.op_deref()).op_deref());
                        let mut min2 = Object::NumberValue_Tagged_Object((*i2.op_deref()).op_deref());
                        let mut max2 = Object::NumberValue_Tagged_Object((*j2.op_deref()).op_deref());
                        if min1 > max1 {
                            swap_f64(&raw mut min1, &raw mut max1);
                        }
                        if min2 > max2 {
                            swap_f64(&raw mut min2, &raw mut max2);
                        }
                        let type1 = Types::Range(&raw mut (*this).T, min1, max1);
                        let type2 = Types::Range(&raw mut (*this).T, min2, max2);
                        rt::check!(
                            Type::Is(&raw const type1, type2) == (min1 >= min2 && max1 <= max2),
                            V8_Fatal,
                            c"type1.Is(type2) == (min1 >= min2 && max1 <= max2)"
                        );
                        WrappedIterator_f9fe::op_inc(&raw mut j2);
                    }
                    WrappedIterator_f9fe::op_inc(&raw mut i2);
                }
                WrappedIterator_f9fe::op_inc(&raw mut j1);
            }
            WrappedIterator_f9fe::op_inc(&raw mut i1);
        }
        // Constant(V1).Is(Constant(V2)) iff V1 = V2
        for value1 in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
            vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
        ) {
            for value2 in rt::values(
                vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
                vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
            ) {
                let const_type1 = Types::Constant_Handle_Object(&raw mut (*this).T, value1);
                let const_type2 = Types::Constant_Handle_Object(&raw mut (*this).T, value2);
                if const_type1.IsOtherNumberConstant() && const_type2.IsOtherNumberConstant() {
                    rt::check!(Type::Is(&raw const const_type1, const_type2) == ((*Type::AsOtherNumberConstant(&raw const const_type1)).Value() == (*Type::AsOtherNumberConstant(&raw const const_type2)).Value()), V8_Fatal, c"const_type1.Is(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.IsRange() && const_type2.IsRange() {
                    rt::check!(Self::Equal(this, const_type1, const_type2) == (RangeType::Min(Type::AsRange(&raw const const_type1)) == RangeType::Min(Type::AsRange(&raw const const_type2)) && RangeType::Max(Type::AsRange(&raw const const_type1)) == RangeType::Max(Type::AsRange(&raw const const_type2))), V8_Fatal, c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if Type::IsSingleton(&raw const const_type1) && Type::IsSingleton(&raw const const_type2) {
                    rt::check!(
                        Type::Is(&raw const const_type1, const_type2)
                            == value1.op_deref().base.op_eq_1_usize(value2.op_deref().base),
                        V8_Fatal,
                        c"const_type1.Is(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Lub(Range(x,y)).Is(T.Union(T.Integral32, T.OtherNumber))
        for mut type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if type_.IsRange() {
                let lub = Type::BitsetLubForTesting(&raw mut type_);
                rt::check!(Type::Is(&raw const lub, (*this).T.PlainNumber), V8_Fatal, c"lub.Is(T.PlainNumber)");
            }
        }
        Self::CheckUnordered(this, (*this).T.Boolean, (*this).T.Null);
        Self::CheckUnordered(this, (*this).T.Undefined, (*this).T.Null);
        Self::CheckUnordered(this, (*this).T.Boolean, (*this).T.Undefined);
        Self::CheckSub(this, (*this).T.SignedSmall, (*this).T.Number);
        Self::CheckSub(this, (*this).T.Signed32, (*this).T.Number);
        Self::CheckSubOrEqual(this, (*this).T.SignedSmall, (*this).T.Signed32);
        Self::CheckUnordered(this, (*this).T.SignedSmall, (*this).T.MinusZero);
        Self::CheckUnordered(this, (*this).T.Signed32, (*this).T.Unsigned32);
        Self::CheckSub(this, (*this).T.UniqueName, (*this).T.Name);
        Self::CheckSub(this, (*this).T.String_, (*this).T.Name);
        Self::CheckSub(this, (*this).T.InternalizedString, (*this).T.String_);
        Self::CheckSub(this, (*this).T.InternalizedString, (*this).T.UniqueName);
        Self::CheckSub(this, (*this).T.InternalizedString, (*this).T.Name);
        Self::CheckSub(this, (*this).T.Symbol, (*this).T.UniqueName);
        Self::CheckSub(this, (*this).T.Symbol, (*this).T.Name);
        Self::CheckUnordered(this, (*this).T.String_, (*this).T.UniqueName);
        Self::CheckUnordered(this, (*this).T.String_, (*this).T.Symbol);
        Self::CheckUnordered(this, (*this).T.InternalizedString, (*this).T.Symbol);
        Self::CheckSub(this, (*this).T.Object, (*this).T.Receiver);
        Self::CheckSub(this, (*this).T.Proxy, (*this).T.Receiver);
        Self::CheckSub(this, (*this).T.Array, (*this).T.Object);
        Self::CheckSub(this, (*this).T.OtherObject, (*this).T.Object);
        Self::CheckSub(this, (*this).T.OtherUndetectable, (*this).T.Object);
        Self::CheckUnordered(this, (*this).T.Object, (*this).T.Proxy);
        Self::CheckUnordered(this, (*this).T.Array, (*this).T.Undetectable);
        Self::CheckUnordered(this, (*this).T.OtherObject, (*this).T.Undetectable);
        Self::CheckSub(this, (*this).T.SmiConstant, (*this).T.SignedSmall);
        Self::CheckSub(this, (*this).T.SmiConstant, (*this).T.Signed32);
        Self::CheckSub(this, (*this).T.SmiConstant, (*this).T.Number);
        Self::CheckSub(this, (*this).T.ObjectConstant1, (*this).T.Object);
        Self::CheckSub(this, (*this).T.ObjectConstant2, (*this).T.Object);
        Self::CheckSub(this, (*this).T.ArrayConstant, (*this).T.Object);
        Self::CheckSub(this, (*this).T.ArrayConstant, (*this).T.Array);
        Self::CheckSub(this, (*this).T.ArrayConstant, (*this).T.Receiver);
        Self::CheckSub(this, (*this).T.UninitializedConstant, (*this).T.Internal);
        Self::CheckUnordered(this, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2);
        Self::CheckUnordered(this, (*this).T.ObjectConstant1, (*this).T.ArrayConstant);
        Self::CheckUnordered(this, (*this).T.UninitializedConstant, (*this).T.Null);
        Self::CheckUnordered(this, (*this).T.UninitializedConstant, (*this).T.Undefined);
    }

    #[inline]
    pub unsafe fn Maybe(this: *mut Self) {
        // T.Maybe(Any) iff T inhabited
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(
                Type::Maybe(&raw const type_, (*this).T.Any) == !type_.IsNone(),
                V8_Fatal,
                c"type.Maybe(T.Any) == !type.IsNone()"
            );
        }
        // T.Maybe(None) never
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(!Type::Maybe(&raw const type_, (*this).T.None_), V8_Fatal, c"!type.Maybe(T.None)");
        }
        // Reflexivity upto Inhabitation: T.Maybe(T) iff T inhabited
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            rt::check!(
                Type::Maybe(&raw const type_, type_) == !type_.IsNone(),
                V8_Fatal,
                c"type.Maybe(type) == !type.IsNone()"
            );
        }
        // Symmetry: T1.Maybe(T2) iff T2.Maybe(T1)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                rt::check!(
                    Type::Maybe(&raw const type1, type2) == Type::Maybe(&raw const type2, type1),
                    V8_Fatal,
                    c"type1.Maybe(type2) == type2.Maybe(type1)"
                );
            }
        }
        // T1.Maybe(T2) implies T1, T2 inhabited
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                rt::check!(
                    !Type::Maybe(&raw const type1, type2) || (!type1.IsNone() && !type2.IsNone()),
                    V8_Fatal,
                    c"!type1.Maybe(type2) || (!type1.IsNone() && !type2.IsNone())"
                );
            }
        }
        // T1.Maybe(T2) implies Intersect(T1, T2) inhabited
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let intersect12 = Types::Intersect(&raw mut (*this).T, type1, type2);
                rt::check!(
                    !Type::Maybe(&raw const type1, type2) || !intersect12.IsNone(),
                    V8_Fatal,
                    c"!type1.Maybe(type2) || !intersect12.IsNone()"
                );
            }
        }
        // T1.Is(T2) and T1 inhabited implies T1.Maybe(T2)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                rt::check!(
                    !(Type::Is(&raw const type1, type2) && !type1.IsNone()) || Type::Maybe(&raw const type1, type2),
                    V8_Fatal,
                    c"!(type1.Is(type2) && !type1.IsNone()) || type1.Maybe(type2)"
                );
            }
        }
        // Constant(V1).Maybe(Constant(V2)) iff V1 = V2
        for value1 in rt::values(
            vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
            vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
        ) {
            for value2 in rt::values(
                vector_Handle_Object::begin(&raw mut (*this).T.values).__i_,
                vector_Handle_Object::end(&raw mut (*this).T.values).__i_,
            ) {
                let const_type1 = Types::Constant_Handle_Object(&raw mut (*this).T, value1);
                let const_type2 = Types::Constant_Handle_Object(&raw mut (*this).T, value2);
                if const_type1.IsOtherNumberConstant() && const_type2.IsOtherNumberConstant() {
                    rt::check!(Type::Maybe(&raw const const_type1, const_type2) == ((*Type::AsOtherNumberConstant(&raw const const_type1)).Value() == (*Type::AsOtherNumberConstant(&raw const const_type2)).Value()), V8_Fatal, c"const_type1.Maybe(const_type2) == (const_type1.AsOtherNumberConstant()->Value() == const_type2.AsOtherNumberConstant()->Value())");
                } else if const_type1.IsRange() && const_type2.IsRange() {
                    rt::check!(Self::Equal(this, const_type1, const_type2) == (RangeType::Min(Type::AsRange(&raw const const_type1)) == RangeType::Min(Type::AsRange(&raw const const_type2)) && RangeType::Max(Type::AsRange(&raw const const_type1)) == RangeType::Max(Type::AsRange(&raw const const_type2))), V8_Fatal, c"Equal(const_type1, const_type2) == ((const_type1.AsRange()->Min() == const_type2.AsRange()->Min()) && (const_type1.AsRange()->Max() == const_type2.AsRange()->Max()))");
                } else if Type::IsSingleton(&raw const const_type1) && Type::IsSingleton(&raw const const_type2) {
                    rt::check!(
                        Type::Maybe(&raw const const_type1, const_type2)
                            == value1.op_deref().base.op_eq_1_usize(value2.op_deref().base),
                        V8_Fatal,
                        c"const_type1.Maybe(const_type2) == (*value1 == *value2)"
                    );
                }
            }
        }
        // Basic types
        Self::CheckDisjoint(this, (*this).T.Boolean, (*this).T.Null);
        Self::CheckDisjoint(this, (*this).T.Undefined, (*this).T.Null);
        Self::CheckDisjoint(this, (*this).T.Boolean, (*this).T.Undefined);
        Self::CheckOverlap(this, (*this).T.SignedSmall, (*this).T.Number);
        Self::CheckOverlap(this, (*this).T.NaN, (*this).T.Number);
        Self::CheckDisjoint(this, (*this).T.Signed32, (*this).T.NaN);
        Self::CheckOverlap(this, (*this).T.UniqueName, (*this).T.Name);
        Self::CheckOverlap(this, (*this).T.String_, (*this).T.Name);
        Self::CheckOverlap(this, (*this).T.InternalizedString, (*this).T.String_);
        Self::CheckOverlap(this, (*this).T.InternalizedString, (*this).T.UniqueName);
        Self::CheckOverlap(this, (*this).T.InternalizedString, (*this).T.Name);
        Self::CheckOverlap(this, (*this).T.Symbol, (*this).T.UniqueName);
        Self::CheckOverlap(this, (*this).T.Symbol, (*this).T.Name);
        Self::CheckOverlap(this, (*this).T.String_, (*this).T.UniqueName);
        Self::CheckDisjoint(this, (*this).T.String_, (*this).T.Symbol);
        Self::CheckDisjoint(this, (*this).T.InternalizedString, (*this).T.Symbol);
        Self::CheckOverlap(this, (*this).T.Object, (*this).T.Receiver);
        Self::CheckOverlap(this, (*this).T.OtherObject, (*this).T.Object);
        Self::CheckOverlap(this, (*this).T.Proxy, (*this).T.Receiver);
        Self::CheckDisjoint(this, (*this).T.Object, (*this).T.Proxy);
        // Structural types
        Self::CheckOverlap(this, (*this).T.SmiConstant, (*this).T.SignedSmall);
        Self::CheckOverlap(this, (*this).T.SmiConstant, (*this).T.Signed32);
        Self::CheckOverlap(this, (*this).T.SmiConstant, (*this).T.Number);
        Self::CheckOverlap(this, (*this).T.ObjectConstant1, (*this).T.Object);
        Self::CheckOverlap(this, (*this).T.ObjectConstant2, (*this).T.Object);
        Self::CheckOverlap(this, (*this).T.ArrayConstant, (*this).T.Object);
        Self::CheckOverlap(this, (*this).T.ArrayConstant, (*this).T.Receiver);
        Self::CheckOverlap(this, (*this).T.ObjectConstant1, (*this).T.ObjectConstant1);
        Self::CheckDisjoint(this, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2);
        Self::CheckDisjoint(this, (*this).T.ObjectConstant1, (*this).T.ArrayConstant);
    }

    #[inline]
    pub unsafe fn Union1(this: *mut Self) {
        // Identity: Union(T, None) = T
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let union_type = Types::Union(&raw mut (*this).T, type_, (*this).T.None_);
            Self::CheckEqual(this, union_type, type_);
        }
        // Domination: Union(T, Any) = Any
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let union_type = Types::Union(&raw mut (*this).T, type_, (*this).T.Any);
            Self::CheckEqual(this, union_type, (*this).T.Any);
        }
        // Idempotence: Union(T, T) = T
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let union_type = Types::Union(&raw mut (*this).T, type_, type_);
            Self::CheckEqual(this, union_type, type_);
        }
        // Commutativity: Union(T1, T2) = Union(T2, T1)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                let union21 = Types::Union(&raw mut (*this).T, type2, type1);
                Self::CheckEqual(this, union12, union21);
            }
        }
        // Meet: T1.Is(Union(T1, T2)) and T2.Is(Union(T1, T2))
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                rt::check!(Type::Is(&raw const type1, union12), V8_Fatal, c"type1.Is(union12)");
                rt::check!(Type::Is(&raw const type2, union12), V8_Fatal, c"type2.Is(union12)");
            }
        }
        // Upper Boundedness: T1.Is(T2) implies Union(T1, T2) = T2
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let union12 = Types::Union(&raw mut (*this).T, type1, type2);
                if Type::Is(&raw const type1, type2) {
                    Self::CheckEqual(this, union12, type2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Union3(this: *mut Self) {
        // Monotonicity: T1.Is(T2) or T1.Is(T3) implies T1.Is(Union(T2, T3))
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let _scope =
                rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                for type3 in rt::values(
                    vector_Type::begin(&raw mut (*this).T.types).__i_,
                    vector_Type::end(&raw mut (*this).T.types).__i_,
                ) {
                    let union23 = Types::Union(&raw mut (*this).T, type2, type3);
                    rt::check!(
                        !(Type::Is(&raw const type1, type2) || Type::Is(&raw const type1, type3))
                            || Type::Is(&raw const type1, union23),
                        V8_Fatal,
                        c"!(type1.Is(type2) || type1.Is(type3)) || type1.Is(union23)"
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Union4(this: *mut Self) {
        // Constant-constant
        Self::CheckSub(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2),
            (*this).T.Object,
        );
        Self::CheckOverlap(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ArrayConstant),
            (*this).T.OtherObject,
        );
        Self::CheckOverlap(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ArrayConstant),
            (*this).T.OtherObject,
        );
        Self::CheckDisjoint(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ArrayConstant),
            (*this).T.Number,
        );
        // Bitset-constant
        Self::CheckSub(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.Signed32),
            Types::Union(&raw mut (*this).T, (*this).T.Object, (*this).T.Number),
        );
        Self::CheckSub(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.OtherObject),
            (*this).T.Object,
        );
        Self::CheckUnordered(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.String_),
            (*this).T.OtherObject,
        );
        Self::CheckOverlap(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.String_),
            (*this).T.Object,
        );
        Self::CheckDisjoint(
            this,
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.String_),
            (*this).T.Number,
        );
        // Constant-union
        Self::CheckEqual(
            this,
            Types::Union(
                &raw mut (*this).T,
                (*this).T.ObjectConstant1,
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2),
            ),
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant2, (*this).T.ObjectConstant1),
        );
        Self::CheckEqual(
            this,
            Types::Union(
                &raw mut (*this).T,
                Types::Union(&raw mut (*this).T, (*this).T.ArrayConstant, (*this).T.ObjectConstant2),
                (*this).T.ObjectConstant1,
            ),
            Types::Union(
                &raw mut (*this).T,
                (*this).T.ObjectConstant2,
                Types::Union(&raw mut (*this).T, (*this).T.ArrayConstant, (*this).T.ObjectConstant1),
            ),
        );
        // Union-union
        Self::CheckEqual(
            this,
            Types::Union(
                &raw mut (*this).T,
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant2, (*this).T.ObjectConstant1),
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2),
            ),
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant2, (*this).T.ObjectConstant1),
        );
    }

    #[inline]
    pub unsafe fn Intersect(this: *mut Self) {
        // Identity: Intersect(T, Any) = T
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let intersect_type = Types::Intersect(&raw mut (*this).T, type_, (*this).T.Any);
            Self::CheckEqual(this, intersect_type, type_);
        }
        // Domination: Intersect(T, None) = None
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let intersect_type = Types::Intersect(&raw mut (*this).T, type_, (*this).T.None_);
            Self::CheckEqual(this, intersect_type, (*this).T.None_);
        }
        // Idempotence: Intersect(T, T) = T
        for type_ in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let intersect_type = Types::Intersect(&raw mut (*this).T, type_, type_);
            Self::CheckEqual(this, intersect_type, type_);
        }
        // Commutativity: Intersect(T1, T2) = Intersect(T2, T1)
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let intersect12 = Types::Intersect(&raw mut (*this).T, type1, type2);
                let intersect21 = Types::Intersect(&raw mut (*this).T, type2, type1);
                Self::CheckEqual(this, intersect12, intersect21);
            }
        }
        // Lower Boundedness: T1.Is(T2) implies Intersect(T1, T2) = T1
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                let intersect12 = Types::Intersect(&raw mut (*this).T, type1, type2);
                if Type::Is(&raw const type1, type2) {
                    Self::CheckEqual(this, intersect12, type1);
                }
            }
        }
        // Monotonicity: T1.Is(T2) and T1.Is(T3) implies T1.Is(Intersect(T2, T3))
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            let _scope =
                rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
            for type2 in rt::values(
                vector_Type::begin(&raw mut (*this).T.types).__i_,
                vector_Type::end(&raw mut (*this).T.types).__i_,
            ) {
                for type3 in rt::values(
                    vector_Type::begin(&raw mut (*this).T.types).__i_,
                    vector_Type::end(&raw mut (*this).T.types).__i_,
                ) {
                    let intersect23 = Types::Intersect(&raw mut (*this).T, type2, type3);
                    rt::check!(
                        !(Type::Is(&raw const type1, type2) && Type::Is(&raw const type1, type3))
                            || Type::Is(&raw const type1, intersect23),
                        V8_Fatal,
                        c"!(type1.Is(type2) && type1.Is(type3)) || type1.Is(intersect23)"
                    );
                }
            }
        }
        // Constant-union
        Self::CheckEqual(
            this,
            Types::Intersect(
                &raw mut (*this).T,
                (*this).T.ObjectConstant1,
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2),
            ),
            (*this).T.ObjectConstant1,
        );
        Self::CheckEqual(
            this,
            Types::Intersect(
                &raw mut (*this).T,
                (*this).T.SmiConstant,
                Types::Union(&raw mut (*this).T, (*this).T.Number, (*this).T.ObjectConstant2),
            ),
            (*this).T.SmiConstant,
        );
        // Union-union
        Self::CheckEqual(
            this,
            Types::Intersect(
                &raw mut (*this).T,
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant2, (*this).T.ObjectConstant1),
                Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant1, (*this).T.ObjectConstant2),
            ),
            Types::Union(&raw mut (*this).T, (*this).T.ObjectConstant2, (*this).T.ObjectConstant1),
        );
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self) {
        // GetRange(Range(a, b)) = Range(a, b).
        for type1 in rt::values(
            vector_Type::begin(&raw mut (*this).T.types).__i_,
            vector_Type::end(&raw mut (*this).T.types).__i_,
        ) {
            if type1.IsRange() {
                let range = Type::AsRange(&Type::GetRange(&raw const type1));
                rt::check!(
                    Type::Min(&raw const type1) == RangeType::Min(range),
                    V8_Fatal,
                    c"type1.Min() == range->Min()"
                );
                rt::check!(
                    Type::Max(&raw const type1) == RangeType::Max(range),
                    V8_Fatal,
                    c"type1.Max() == range->Max()"
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_IsSomeType_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_IsSomeType_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_IsSomeType_Test),
    pub delete: unsafe fn(*mut TypesTest_IsSomeType_Test),
    pub SetUp: unsafe fn(*mut TypesTest_IsSomeType_Test),
    pub TearDown: unsafe fn(*mut TypesTest_IsSomeType_Test),
    pub TestBody: unsafe fn(*mut TypesTest_IsSomeType_Test),
    pub Setup: unsafe fn(*mut TypesTest_IsSomeType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_IsSomeType_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_IsSomeType_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_IsSomeType_Test_vtable {
            destroy: TypesTest_IsSomeType_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_IsSomeType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_IsSomeType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_IsSomeType_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::IsSomeType(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_IsSomeType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_IsSomeType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_IsSomeType_Test_test_info_() {
    *TypesTest_IsSomeType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ccdf);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsSomeType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    938,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                938,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                938,
            ),
            unique_ptr_ccdf::release({
                *t_4.p() = make_unique_899f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_IsSomeType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetType_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetType_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_BitsetType_Test),
    pub delete: unsafe fn(*mut TypesTest_BitsetType_Test),
    pub SetUp: unsafe fn(*mut TypesTest_BitsetType_Test),
    pub TearDown: unsafe fn(*mut TypesTest_BitsetType_Test),
    pub TestBody: unsafe fn(*mut TypesTest_BitsetType_Test),
    pub Setup: unsafe fn(*mut TypesTest_BitsetType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_BitsetType_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_BitsetType_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_BitsetType_Test_vtable {
            destroy: TypesTest_BitsetType_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_BitsetType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_BitsetType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_BitsetType_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Bitset(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_BitsetType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_BitsetType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_BitsetType_Test_test_info_() {
    *TypesTest_BitsetType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e1a);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitsetType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    939,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                939,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                939,
            ),
            unique_ptr_3e1a::release({
                *t_4.p() = __Cr_make_unique_9321_712_59321();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_BitsetType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_ConstantType_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_ConstantType_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_ConstantType_Test),
    pub delete: unsafe fn(*mut TypesTest_ConstantType_Test),
    pub SetUp: unsafe fn(*mut TypesTest_ConstantType_Test),
    pub TearDown: unsafe fn(*mut TypesTest_ConstantType_Test),
    pub TestBody: unsafe fn(*mut TypesTest_ConstantType_Test),
    pub Setup: unsafe fn(*mut TypesTest_ConstantType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_ConstantType_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_ConstantType_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_ConstantType_Test_vtable {
            destroy: TypesTest_ConstantType_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_ConstantType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_ConstantType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_ConstantType_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Constant(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_ConstantType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_ConstantType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_ConstantType_Test_test_info_() {
    *TypesTest_ConstantType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f157);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstantType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    940,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                940,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                940,
            ),
            unique_ptr_f157::release({
                *t_4.p() = make_unique_7960();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_ConstantType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_RangeType_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_RangeType_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_RangeType_Test),
    pub delete: unsafe fn(*mut TypesTest_RangeType_Test),
    pub SetUp: unsafe fn(*mut TypesTest_RangeType_Test),
    pub TearDown: unsafe fn(*mut TypesTest_RangeType_Test),
    pub TestBody: unsafe fn(*mut TypesTest_RangeType_Test),
    pub Setup: unsafe fn(*mut TypesTest_RangeType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_RangeType_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_RangeType_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_RangeType_Test_vtable {
            destroy: TypesTest_RangeType_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_RangeType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_RangeType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_RangeType_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Range(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_RangeType_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_RangeType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_RangeType_Test_test_info_() {
    *TypesTest_RangeType_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_737f);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RangeType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    941,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                941,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                941,
            ),
            unique_ptr_737f::release({
                *t_4.p() = make_unique_b843();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_RangeType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_MinMax_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_MinMax_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_MinMax_Test),
    pub delete: unsafe fn(*mut TypesTest_MinMax_Test),
    pub SetUp: unsafe fn(*mut TypesTest_MinMax_Test),
    pub TearDown: unsafe fn(*mut TypesTest_MinMax_Test),
    pub TestBody: unsafe fn(*mut TypesTest_MinMax_Test),
    pub Setup: unsafe fn(*mut TypesTest_MinMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_MinMax_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_MinMax_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_MinMax_Test_vtable {
            destroy: TypesTest_MinMax_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_MinMax_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_MinMax_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_MinMax_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::MinMax(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_MinMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_MinMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_MinMax_Test_test_info_() {
    *TypesTest_MinMax_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0330);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    942,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                942,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                942,
            ),
            unique_ptr_0330::release({
                *t_4.p() = __Cr_make_unique_5e3b_712_b5e3b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_MinMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetGlb_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetGlb_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_BitsetGlb_Test),
    pub delete: unsafe fn(*mut TypesTest_BitsetGlb_Test),
    pub SetUp: unsafe fn(*mut TypesTest_BitsetGlb_Test),
    pub TearDown: unsafe fn(*mut TypesTest_BitsetGlb_Test),
    pub TestBody: unsafe fn(*mut TypesTest_BitsetGlb_Test),
    pub Setup: unsafe fn(*mut TypesTest_BitsetGlb_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_BitsetGlb_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_BitsetGlb_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_BitsetGlb_Test_vtable {
            destroy: TypesTest_BitsetGlb_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_BitsetGlb_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_BitsetGlb_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_BitsetGlb_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::BitsetGlb(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_BitsetGlb_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_BitsetGlb_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_BitsetGlb_Test_test_info_() {
    *TypesTest_BitsetGlb_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e27);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitsetGlb".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    943,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                943,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                943,
            ),
            unique_ptr_8e27::release({
                *t_4.p() = __Cr_make_unique_e7bb_712_fe7bb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_BitsetGlb_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetLub_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_BitsetLub_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_BitsetLub_Test),
    pub delete: unsafe fn(*mut TypesTest_BitsetLub_Test),
    pub SetUp: unsafe fn(*mut TypesTest_BitsetLub_Test),
    pub TearDown: unsafe fn(*mut TypesTest_BitsetLub_Test),
    pub TestBody: unsafe fn(*mut TypesTest_BitsetLub_Test),
    pub Setup: unsafe fn(*mut TypesTest_BitsetLub_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_BitsetLub_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_BitsetLub_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_BitsetLub_Test_vtable {
            destroy: TypesTest_BitsetLub_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_BitsetLub_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_BitsetLub_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_BitsetLub_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::BitsetLub(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_BitsetLub_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_BitsetLub_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_BitsetLub_Test_test_info_() {
    *TypesTest_BitsetLub_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8aa8);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BitsetLub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    944,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                944,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                944,
            ),
            unique_ptr_8aa8::release({
                *t_4.p() = make_unique_6aa1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_BitsetLub_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Is1_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Is1_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Is1_Test),
    pub delete: unsafe fn(*mut TypesTest_Is1_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Is1_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Is1_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Is1_Test),
    pub Setup: unsafe fn(*mut TypesTest_Is1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Is1_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Is1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Is1_Test_vtable {
            destroy: TypesTest_Is1_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Is1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Is1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Is1_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Is1(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Is1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Is1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Is1_Test_test_info_() {
    *TypesTest_Is1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e0d);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Is1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    945,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                945,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                945,
            ),
            unique_ptr_4e0d::release({
                *t_4.p() = make_unique_c7f1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Is1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Is2_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Is2_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Is2_Test),
    pub delete: unsafe fn(*mut TypesTest_Is2_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Is2_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Is2_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Is2_Test),
    pub Setup: unsafe fn(*mut TypesTest_Is2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Is2_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Is2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Is2_Test_vtable {
            destroy: TypesTest_Is2_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Is2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Is2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Is2_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Is2(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Is2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Is2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Is2_Test_test_info_() {
    *TypesTest_Is2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_605e_d605e);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Is2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    946,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                946,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                946,
            ),
            __Cr_unique_ptr_605e_d605e::release({
                *t_4.p() = make_unique_1777();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Is2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Maybe_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Maybe_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Maybe_Test),
    pub delete: unsafe fn(*mut TypesTest_Maybe_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Maybe_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Maybe_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Maybe_Test),
    pub Setup: unsafe fn(*mut TypesTest_Maybe_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Maybe_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Maybe_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Maybe_Test_vtable {
            destroy: TypesTest_Maybe_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Maybe_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Maybe_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Maybe_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Maybe(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Maybe_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Maybe_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Maybe_Test_test_info_() {
    *TypesTest_Maybe_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1698_01698);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Maybe".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    947,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                947,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                947,
            ),
            __Cr_unique_ptr_1698_01698::release({
                *t_4.p() = make_unique_7115();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Maybe_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union1_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union1_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Union1_Test),
    pub delete: unsafe fn(*mut TypesTest_Union1_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Union1_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Union1_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Union1_Test),
    pub Setup: unsafe fn(*mut TypesTest_Union1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Union1_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Union1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Union1_Test_vtable {
            destroy: TypesTest_Union1_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Union1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Union1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Union1_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Union1(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Union1_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Union1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Union1_Test_test_info_() {
    *TypesTest_Union1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9dfa);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    948,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                948,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                948,
            ),
            unique_ptr_9dfa::release({
                *t_4.p() = make_unique_408d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Union1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union2_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union2_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Union2_Test),
    pub delete: unsafe fn(*mut TypesTest_Union2_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Union2_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Union2_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Union2_Test),
    pub Setup: unsafe fn(*mut TypesTest_Union2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Union2_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Union2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Union2_Test_vtable {
            destroy: TypesTest_Union2_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Union2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Union2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Union2_Test {
    pub unsafe fn TestBody(this: *mut Self) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Union2_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Union2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Union2_Test_test_info_() {
    *TypesTest_Union2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3799);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    949,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                949,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                949,
            ),
            unique_ptr_3799::release({
                *t_4.p() = make_unique_bf85();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Union2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union3_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union3_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Union3_Test),
    pub delete: unsafe fn(*mut TypesTest_Union3_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Union3_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Union3_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Union3_Test),
    pub Setup: unsafe fn(*mut TypesTest_Union3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Union3_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Union3_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Union3_Test_vtable {
            destroy: TypesTest_Union3_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Union3_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Union3_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Union3_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Union3(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Union3_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Union3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Union3_Test_test_info_() {
    *TypesTest_Union3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed2f);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    950,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                950,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                950,
            ),
            unique_ptr_ed2f::release({
                *t_4.p() = make_unique_1f9c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Union3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union4_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Union4_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Union4_Test),
    pub delete: unsafe fn(*mut TypesTest_Union4_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Union4_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Union4_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Union4_Test),
    pub Setup: unsafe fn(*mut TypesTest_Union4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Union4_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Union4_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Union4_Test_vtable {
            destroy: TypesTest_Union4_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Union4_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Union4_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Union4_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Union4(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Union4_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Union4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Union4_Test_test_info_() {
    *TypesTest_Union4_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a46d);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    951,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                951,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                951,
            ),
            unique_ptr_a46d::release({
                *t_4.p() = make_unique_c7f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Union4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Intersect_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Intersect_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Intersect_Test),
    pub delete: unsafe fn(*mut TypesTest_Intersect_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Intersect_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Intersect_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Intersect_Test),
    pub Setup: unsafe fn(*mut TypesTest_Intersect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Intersect_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Intersect_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Intersect_Test_vtable {
            destroy: TypesTest_Intersect_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Intersect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Intersect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Intersect_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::Intersect(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_Intersect_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Intersect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Intersect_Test_test_info_() {
    *TypesTest_Intersect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e70);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Intersect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    952,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                952,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                952,
            ),
            unique_ptr_2e70::release({
                *t_4.p() = make_unique_1055();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Intersect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Distributivity_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_Distributivity_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_Distributivity_Test),
    pub delete: unsafe fn(*mut TypesTest_Distributivity_Test),
    pub SetUp: unsafe fn(*mut TypesTest_Distributivity_Test),
    pub TearDown: unsafe fn(*mut TypesTest_Distributivity_Test),
    pub TestBody: unsafe fn(*mut TypesTest_Distributivity_Test),
    pub Setup: unsafe fn(*mut TypesTest_Distributivity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_Distributivity_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_Distributivity_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_Distributivity_Test_vtable {
            destroy: TypesTest_Distributivity_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_Distributivity_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_Distributivity_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_Distributivity_Test {
    pub unsafe fn TestBody(this: *mut Self) {}

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) =
            &raw const TypesTest_Distributivity_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_Distributivity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_Distributivity_Test_test_info_() {
    *TypesTest_Distributivity_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_86ae_e86ae);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Distributivity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    953,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                953,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                953,
            ),
            __Cr_unique_ptr_86ae_e86ae::release({
                *t_4.p() = __Cr_make_unique_20b9_712_b20b9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_Distributivity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_GetRange_Test {
    pub base: TypesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypesTest_GetRange_Test_vtable {
    pub destroy: unsafe fn(*mut TypesTest_GetRange_Test),
    pub delete: unsafe fn(*mut TypesTest_GetRange_Test),
    pub SetUp: unsafe fn(*mut TypesTest_GetRange_Test),
    pub TearDown: unsafe fn(*mut TypesTest_GetRange_Test),
    pub TestBody: unsafe fn(*mut TypesTest_GetRange_Test),
    pub Setup: unsafe fn(*mut TypesTest_GetRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TypesTest_GetRange_Test_VTABLE: rt::Const<(rt::VTable<TypesTest_GetRange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypesTest_GetRange_Test_vtable {
            destroy: TypesTest_GetRange_Test::dtor,
            delete: |p0| unsafe {
                TypesTest_GetRange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TypesTest_GetRange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TypesTest_GetRange_Test {
    pub unsafe fn TestBody(this: *mut Self) { TypesTest::GetRange(this as *mut TypesTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TypesTest::ctor(this as *mut TypesTest);
        *(this as *mut *const rt::Table) = &raw const TypesTest_GetRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TypesTest_GetRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TypesTest_GetRange_Test_test_info_() {
    *TypesTest_GetRange_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e065);
        string::ctor_0(t_1.p(), c"TypesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    954,
                );
                t_2.live()
            },
            GetTypeId_TypesTest(),
            SuiteApiResolver_TypesTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                954,
            ),
            SuiteApiResolver_TypesTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/types-unittest.cc".as_ptr(),
                954,
            ),
            unique_ptr_e065::release({
                *t_4.p() = make_unique_62dd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TypesTest_GetRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypesTest::dtor(this as *mut TypesTest); }
}
